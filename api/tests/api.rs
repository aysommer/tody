//! Exercise the router against a real temporary SQLite file.

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use serde_json::{Value, json};
use std::path::PathBuf;
use tower::ServiceExt;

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
    let mut builder = Request::builder().uri(path).method(method);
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
    let app = tody::router(pool.clone(), PathBuf::new());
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
            json!({"id":id,"title":"Team's notes","priority":"not_urgent","completed":false,"due_date":null})
        );
    }
    pool.close().await;
    let reopened = tody::db::open(&path).await.unwrap();
    let rows = tody::db::list(&reopened).await.unwrap();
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
    let app = tody::router(pool.clone(), PathBuf::new());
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
            "/api/tasks/5",
            Some(invalid),
            S::UNPROCESSABLE_ENTITY,
        )
        .await;
    }
    let edited = send(
        &app,
        "PATCH",
        "/api/tasks/5",
        Some(json!({"completed":true,"title":" Updated "})),
        S::OK,
    )
    .await;
    assert_eq!(
        edited,
        json!({"id":5,"title":"Updated","completed":true,"due_date":"2028-02-29","priority":"high"})
    );
    let cleared = send(
        &app,
        "PATCH",
        "/api/tasks/5",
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
            Some(json!({"ids":ids})),
            S::CONFLICT,
        )
        .await;
    }
    send(
        &app,
        "PUT",
        "/api/tasks/order",
        Some(json!({"ids":[5,4]})),
        S::NO_CONTENT,
    )
    .await;
    pool.close().await;
    let pool = tody::db::open(&path).await.unwrap();
    let rows = tody::db::list(&pool).await.unwrap();
    assert!(rows[0].completed);
    assert_eq!(rows[1].title, "Existing");
    let app = tody::router(pool.clone(), PathBuf::new());
    for id in [4, 5] {
        send(
            &app,
            "DELETE",
            &format!("/api/tasks/{id}"),
            None,
            S::NO_CONTENT,
        )
        .await;
    }
    send(&app, "DELETE", "/api/tasks/5", None, S::NOT_FOUND).await;
    pool.close().await;
    let pool = tody::db::open(&path).await.unwrap();
    assert!(tody::db::list(&pool).await.unwrap().is_empty());
    pool.close().await;
    std::fs::remove_file(path).unwrap();
}
