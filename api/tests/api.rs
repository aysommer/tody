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
    let mut builder = Request::builder().uri(path);
    let payload = if let Some(value) = body {
        builder = builder
            .method("POST")
            .header("content-type", "application/json");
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
        assert_eq!(saved, json!({"id":id,"title":"Team's notes"}));
    }
    pool.close().await;
    let reopened = tody::db::open(&path).await.unwrap();
    let rows = tody::db::list(&reopened).await.unwrap();
    assert_eq!(rows.len(), 12);
    assert_eq!(rows[11].title, "Team's notes");
    reopened.close().await;
    std::fs::remove_file(path).unwrap();
}
