//! HTTP contract for the checklist.

pub mod db;

use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
};
use serde::Deserialize;
use serde_json::json;
use sqlx::SqlitePool;
use std::path::PathBuf;
use tower_http::services::ServeDir;

/// Mount the task routes ahead of the compiled frontend.
pub fn router(pool: SqlitePool, ui: PathBuf) -> Router {
    Router::new()
        .route("/api/tasks", get(list_tasks).post(create_task))
        .route(
            "/openapi.json",
            get(async || {
                (
                    [("content-type", "application/json")],
                    include_str!("../openapi.json"),
                )
            }),
        )
        .route(
            "/docs",
            get(async || axum::response::Html(include_str!("../docs.html"))),
        )
        .fallback_service(ServeDir::new(ui))
        .with_state(pool)
}

async fn list_tasks(State(pool): State<SqlitePool>) -> Result<Json<Vec<db::Task>>, ApiError> {
    Ok(Json(db::list(&pool).await?))
}

#[derive(Deserialize)]
struct NewTask {
    title: String,
}

impl NewTask {
    fn validated_title(self) -> Result<String, ApiError> {
        let title = self.title.trim();
        match title.chars().count() {
            0 => Err(ApiError::Invalid(
                "string_too_short",
                "Title cannot be empty",
            )),
            1..=200 => Ok(title.to_owned()),
            _ => Err(ApiError::Invalid(
                "string_too_long",
                "Title cannot exceed 200 characters",
            )),
        }
    }
}

async fn create_task(
    State(pool): State<SqlitePool>,
    body: Result<Json<NewTask>, JsonRejection>,
) -> Result<(StatusCode, Json<db::Task>), ApiError> {
    let Json(input) = body.map_err(|_| {
        ApiError::Invalid("value_error", "Expected a JSON object with a string title")
    })?;
    let task = db::insert(&pool, input.validated_title()?).await?;
    Ok((StatusCode::CREATED, Json(task)))
}

#[derive(Debug)]
enum ApiError {
    Invalid(&'static str, &'static str),
    Database(sqlx::Error),
}

impl From<sqlx::Error> for ApiError {
    fn from(error: sqlx::Error) -> Self {
        Self::Database(error)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        match self {
            Self::Invalid(kind, message) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(json!({"detail":[{"loc":["body","title"], "msg":message, "type":kind}]})),
            )
                .into_response(),
            Self::Database(error) => {
                eprintln!("Database operation failed: {error}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({"detail":"Database operation failed"})),
                )
                    .into_response()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_before_counting_unicode_characters() {
        let title = "🍎".repeat(200);
        let input = NewTask {
            title: format!("  {title}  "),
        };
        assert_eq!(input.validated_title().unwrap(), title);
        assert!(
            NewTask {
                title: "🍎".repeat(201)
            }
            .validated_title()
            .is_err()
        );
    }
}
