//! HTTP contract for the checklist.

pub mod db;

use axum::{
    Json, Router,
    extract::{Path, State, rejection::JsonRejection},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, patch, put},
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
        .route("/api/tasks/{id}", patch(update_task).delete(delete_task))
        .route("/api/tasks/order", put(reorder_tasks))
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

/// Distinguish an omitted field from a JSON null. Only the due date is nullable.
fn supplied<'de, T: Deserialize<'de>, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(d).map(Some)
}

#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct Changes {
    #[serde(deserialize_with = "supplied")]
    title: Option<String>,
    #[serde(deserialize_with = "supplied")]
    completed: Option<bool>,
    #[serde(deserialize_with = "supplied")]
    due_date: Option<Option<String>>,
    #[serde(deserialize_with = "supplied")]
    priority: Option<String>,
}

impl Changes {
    fn validate(&mut self, creating: bool) -> Result<(), ApiError> {
        if let Some(title) = &mut self.title {
            *title = title.trim().to_owned();
            if !(1..=200).contains(&title.chars().count()) {
                return Err(ApiError::Invalid("title", "Use 1 to 200 characters"));
            }
        } else if creating {
            return Err(ApiError::Invalid("title", "Title is required"));
        } else if self.completed.is_none() && self.due_date.is_none() && self.priority.is_none() {
            return Err(ApiError::Invalid("body", "Provide at least one field"));
        }
        if let Some(Some(date)) = &self.due_date
            && !valid_date(date)
        {
            return Err(ApiError::Invalid("due_date", "Use a valid YYYY-MM-DD date"));
        }
        if let Some(priority) = self.priority.as_deref()
            && !matches!(priority, "not_urgent" | "low" | "medium" | "high")
        {
            return Err(ApiError::Invalid("priority", "Unknown priority"));
        }
        Ok(())
    }
}

fn valid_date(date: &str) -> bool {
    if date.len() != 10
        || !date.bytes().enumerate().all(|(i, b)| {
            if i == 4 || i == 7 {
                b == b'-'
            } else {
                b.is_ascii_digit()
            }
        })
    {
        return false;
    }
    let year = date[..4].parse::<u32>().unwrap_or_default();
    let month = date[5..7].parse::<u32>().unwrap_or_default();
    let day = date[8..].parse::<u32>().unwrap_or_default();
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    let days = match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => 0,
    };
    year > 0 && (1..=days).contains(&day)
}

fn parse<T>(body: Result<Json<T>, JsonRejection>) -> Result<T, ApiError> {
    body.map(|Json(value)| value)
        .map_err(|_| ApiError::Invalid("body", "Invalid request fields or types"))
}

async fn create_task(
    State(pool): State<SqlitePool>,
    body: Result<Json<Changes>, JsonRejection>,
) -> Result<(StatusCode, Json<db::Task>), ApiError> {
    let mut input = parse(body)?;
    input.validate(true)?;
    Ok((
        StatusCode::CREATED,
        Json(db::save(&pool, None, input).await?),
    ))
}

async fn update_task(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
    body: Result<Json<Changes>, JsonRejection>,
) -> Result<Json<db::Task>, ApiError> {
    let mut input = parse(body)?;
    input.validate(false)?;
    Ok(Json(db::save(&pool, Some(id), input).await?))
}

async fn delete_task(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    db::delete(&pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct Order {
    ids: Vec<i64>,
}

async fn reorder_tasks(
    State(pool): State<SqlitePool>,
    body: Result<Json<Order>, JsonRejection>,
) -> Result<StatusCode, ApiError> {
    if !db::reorder(&pool, &parse(body)?.ids).await? {
        return Err(ApiError::Conflict);
    }
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Debug)]
enum ApiError {
    Invalid(&'static str, &'static str),
    Conflict,
    Database(sqlx::Error),
}

impl From<sqlx::Error> for ApiError {
    fn from(error: sqlx::Error) -> Self {
        Self::Database(error)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, detail) = match self {
            Self::Invalid(field, message) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                json!([{"loc":["body",field],"msg":message,"type":"value_error"}]),
            ),
            Self::Conflict => (
                StatusCode::CONFLICT,
                json!("Task list changed. Reload before reordering."),
            ),
            Self::Database(sqlx::Error::RowNotFound) => {
                (StatusCode::NOT_FOUND, json!("Task not found"))
            }
            Self::Database(error) => {
                eprintln!("Database operation failed: {error}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    json!("Database operation failed"),
                )
            }
        };
        (status, Json(json!({"detail":detail}))).into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checks_dates() {
        assert!(valid_date("2028-02-29"));
        for date in [
            "2025-02-29",
            "1900-02-29",
            "2027-04-31",
            "0000-01-01",
            "bad",
        ] {
            assert!(!valid_date(date));
        }
    }
    #[test]
    fn trims_before_counting_unicode_characters() {
        let mut input = Changes {
            title: Some(format!("  {}  ", "🍎".repeat(200))),
            ..Default::default()
        };
        input.validate(true).unwrap();
        assert_eq!(input.title.unwrap(), "🍎".repeat(200));
        input.title = Some("🍎".repeat(201));
        assert!(input.validate(true).is_err());
    }
}
