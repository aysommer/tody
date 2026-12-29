//! Exercise the router against a real temporary SQLite file.

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::PathBuf;
use tower::ServiceExt;

fn access() -> tody::security::Access {
    tody::security::Access::parse(&format!(
        "owner editor {:x}\nreader viewer {:x}",
        Sha256::digest("a".repeat(64)),
        Sha256::digest("b".repeat(64))
    ))
    .unwrap()
}

async fn request(app: &Router, path: &str, body: Option<Value>, status: StatusCode) -> Value {
    let method = if body.is_some() { "POST" } else { "GET" };
    send(app, method, path, body, status).await
}

async fn send(
    app: &Router,
    method: &str,
    path: &str,
    body: Option<Value>,
    status: StatusCode,
) -> Value {
    let mut builder = Request::builder()
        .header("authorization", format!("Bearer {}", "a".repeat(64)))
        .uri(path)
        .method(method);
    let payload = if let Some(value) = body {
        builder = builder.header("content-type", "application/json");
        Body::from(value.to_string())
    } else {
        Body::empty()
    };
    let res = app
        .clone()
        .oneshot(builder.body(payload).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), status);
    let bytes = to_bytes(res.into_body(), 1024 * 1024).await.unwrap();
    if bytes.is_empty() {
        return Value::Null;
    }
    serde_json::from_slice(&bytes).unwrap()
}

#[tokio::test]
async fn task_contract_and_restart() {
    let path = std::env::temp_dir().join(format!("tody-test-{}.sqlite3", std::process::id()));
    std::fs::File::create_new(&path).unwrap();
    let pool = tody::db::open(&path).await.unwrap();
    let app = tody::router(pool.clone(), PathBuf::new(), access(), true);
    let route = "/api/tasks";
    let schema = request(&app, "/openapi.json", None, StatusCode::OK).await;
    assert!(schema["paths"][route]["post"]["responses"]["201"].is_object());
    let initial = request(&app, route, None, StatusCode::OK).await;
    let tasks = initial.as_array().unwrap();
    assert_eq!(tasks.len(), 10);
    for (index, task) in tasks.iter().enumerate() {
        assert_eq!(task["id"], index + 1);
        assert!(!task["title"].as_str().unwrap().trim().is_empty());
    }
    for body in [
        json!({}),
        json!({"title":null}),
        json!({"title":42}),
        json!({"title":"  "}),
        json!({"title":"a".repeat(201)}),
    ] {
        let error = request(&app, route, Some(body), StatusCode::UNPROCESSABLE_ENTITY).await;
        assert!(error["detail"].is_array());
    }
    for id in 11..=12 {
        let saved = request(
            &app,
            route,
            Some(json!({"title":"  Team's notes  "})),
            StatusCode::CREATED,
        )
        .await;
        assert_eq!(
            saved,
            json!({"id":id,"version":1,"title":"Team's notes","priority":"not_urgent","completed":false,"due_date":null})
        );
    }
    pool.close().await;
    let reopened = tody::db::open(&path).await.unwrap();
    let rows = tody::db::page(&reopened, 500, 0).await.unwrap();
    assert_eq!(rows.len(), 12);
    assert_eq!(rows[11].title, "Team's notes");
    reopened.close().await;
    std::fs::remove_file(path).unwrap();
}

#[tokio::test]
async fn migrate_edit_reorder_and_delete() {
    use StatusCode as S;
    let path = std::env::temp_dir().join(format!("legacy-{}.sqlite3", std::process::id()));
    std::fs::File::create_new(&path).unwrap();
    let legacy = sqlx::SqlitePool::connect(path.to_str().unwrap())
        .await
        .unwrap();
    sqlx::raw_sql(
        "CREATE TABLE tasks(id INTEGER PRIMARY KEY,title TEXT NOT NULL);
        INSERT INTO tasks VALUES(4,'Existing');",
    )
    .execute(&legacy)
    .await
    .unwrap();
    legacy.close().await;
    let pool = tody::db::open(&path).await.unwrap();
    let app = tody::router(pool.clone(), PathBuf::new(), access(), true);
    let saved = request(
        &app,
        "/api/tasks",
        Some(json!({"title":"New","due_date":"2028-02-29","priority":"high"})),
        S::CREATED,
    )
    .await;
    assert_eq!(saved["id"], 5);
    for invalid in [
        json!({"priority":"urgent"}),
        json!({"completed":null}),
        json!({"due_date":"2027-02-29"}),
        json!({"title":""}),
        json!({}),
    ] {
        send(
            &app,
            "PATCH",
            "/api/tasks/5?version=1",
            Some(invalid),
            S::UNPROCESSABLE_ENTITY,
        )
        .await;
    }
    let edited = send(
        &app,
        "PATCH",
        "/api/tasks/5?version=1",
        Some(json!({"completed":true,"title":" Updated "})),
        S::OK,
    )
    .await;
    assert_eq!(
        edited,
        json!({"id":5,"version":2,"title":"Updated","completed":true,"due_date":"2028-02-29","priority":"high"})
    );
    for method in ["PATCH", "DELETE"] {
        send(
            &app,
            method,
            "/api/tasks/5?version=1",
            Some(json!({"title":"stale"})),
            S::CONFLICT,
        )
        .await;
    }
    send(
        &app,
        "DELETE",
        "/api/tasks/5",
        None,
        S::PRECONDITION_REQUIRED,
    )
    .await;
    let cleared = send(
        &app,
        "PATCH",
        "/api/tasks/5?version=2",
        Some(json!({"due_date":null})),
        S::OK,
    )
    .await;
    assert!(cleared["due_date"].is_null());
    for ids in [vec![4, 4], vec![5], vec![5, 7]] {
        send(
            &app,
            "PUT",
            "/api/tasks/order",
            Some(json!({"previous":[4,5],"ids":ids})),
            S::CONFLICT,
        )
        .await;
    }
    send(
        &app,
        "PUT",
        "/api/tasks/order",
        Some(json!({"previous":[4,5],"ids":[5,4]})),
        S::NO_CONTENT,
    )
    .await;
    send(
        &app,
        "PUT",
        "/api/tasks/order",
        Some(json!({"previous":[4,5],"ids":[4,5]})),
        S::CONFLICT,
    )
    .await;
    pool.close().await;
    let pool = tody::db::open(&path).await.unwrap();
    let rows = tody::db::page(&pool, 500, 0).await.unwrap();
    assert!(rows[0].completed);
    assert_eq!(rows[1].title, "Existing");
    let app = tody::router(pool.clone(), PathBuf::new(), access(), true);
    for id in [4, 5] {
        send(
            &app,
            "DELETE",
            &format!("/api/tasks/{id}?version={}", if id == 4 { 1 } else { 3 }),
            None,
            S::NO_CONTENT,
        )
        .await;
    }
    send(&app, "DELETE", "/api/tasks/5?version=1", None, S::NOT_FOUND).await;
    pool.close().await;
    let pool = tody::db::open(&path).await.unwrap();
    assert!(tody::db::page(&pool, 500, 0).await.unwrap().is_empty());
    pool.close().await;
    std::fs::remove_file(path).unwrap();
}

#[tokio::test]
async fn access_limits_and_headers() {
    use StatusCode as S;
    let pool = sqlx::SqlitePool::connect("sqlite::memory:").await.unwrap();
    let app = tody::router(pool, PathBuf::from("nonexistent"), access(), false);
    for method in ["GET", "POST", "PUT", "PATCH", "DELETE"] {
        let path = match method {
            "PUT" => "/api/tasks/order",
            "DELETE" | "PATCH" => "/api/tasks/1",
            _ => "/api/tasks",
        };
        let unauth = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(method)
                    .uri(path)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(unauth.status(), S::UNAUTHORIZED);
        assert_eq!(unauth.headers()["cache-control"], "no-store");
        assert_eq!(unauth.headers()["x-frame-options"], "DENY");
        if method != "GET" {
            let res = app
                .clone()
                .oneshot(
                    Request::builder()
                        .method(method)
                        .uri(path)
                        .header("authorization", format!("Bearer {}", "b".repeat(64)))
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(res.status(), S::FORBIDDEN);
        }
    }
    for i in 6..=31 {
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/tasks")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(
            res.status(),
            if i <= 30 {
                S::UNAUTHORIZED
            } else {
                S::TOO_MANY_REQUESTS
            }
        );
    }
    for path in ["/docs", "/openapi.json"] {
        let res = app
            .clone()
            .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), S::NOT_FOUND);
        assert!(
            res.headers()["content-security-policy"]
                .to_str()
                .unwrap()
                .contains("frame-ancestors 'none'")
        );
    }
}

#[tokio::test]
async fn quota_and_pagination() {
    let dir = std::env::temp_dir().join(format!("tody-quota-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let pool = tody::db::open(&dir.join("test.db")).await.unwrap();
    sqlx::query(
        "WITH RECURSIVE n(i) AS (VALUES(11) UNION ALL SELECT i+1 FROM n WHERE i<500)
        INSERT INTO tasks(title,position) SELECT 'extra',i FROM n",
    )
    .execute(&pool)
    .await
    .unwrap();
    let app = tody::router(pool.clone(), dir.clone(), access(), false);
    request(
        &app,
        "/api/tasks",
        Some(json!({"title":"over quota"})),
        StatusCode::UNPROCESSABLE_ENTITY,
    )
    .await;
    let page = request(&app, "/api/tasks?limit=2&offset=498", None, StatusCode::OK).await;
    assert_eq!(page.as_array().unwrap().len(), 2);
    assert_eq!(tody::db::page(&pool, 501, 0).await.unwrap().len(), 500);
    pool.close().await;
    std::fs::remove_file(dir.join("test.db")).unwrap();
    std::fs::remove_dir(dir).unwrap();
}
