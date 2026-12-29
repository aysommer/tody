//! SQLite persistence shared by the HTTP handlers.

use serde::Serialize;
use sqlx::{SqlitePool, sqlite::SqliteConnectOptions};
use std::path::Path;

const STARTER_TASKS: [&str; 10] = [
    "Check work email",
    "Agree on a plan for the week",
    "Draft the homepage layout",
    "Review changes with the designer",
    "Update the API documentation",
    "Review the latest code changes",
    "Run the automated tests",
    "Collect feedback from the team",
    "Send the project report",
    "Plan tomorrow's work",
];

#[derive(Debug, Serialize, PartialEq)]
pub struct Task {
    pub id: i64,
    pub title: String,
}

/// Open the existing database or initialize a new one under a write lock.
pub async fn open(path: &Path) -> Result<SqlitePool, sqlx::Error> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let options = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true);
    let pool = SqlitePool::connect_with(options).await?;
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    sqlx::query("CREATE TABLE IF NOT EXISTS tasks (id INTEGER PRIMARY KEY, title TEXT NOT NULL)")
        .execute(&mut *tx)
        .await?;
    let empty: bool = sqlx::query_scalar("SELECT NOT EXISTS(SELECT 1 FROM tasks)")
        .fetch_one(&mut *tx)
        .await?;
    if empty {
        for title in STARTER_TASKS {
            sqlx::query("INSERT INTO tasks (title) VALUES (?)")
                .bind(title)
                .execute(&mut *tx)
                .await?;
        }
    }
    tx.commit().await?;
    Ok(pool)
}

/// Return rows in insertion order, including tasks saved before migration.
pub async fn list(pool: &SqlitePool) -> Result<Vec<Task>, sqlx::Error> {
    let rows = sqlx::query_as::<_, (i64, String)>("SELECT id, title FROM tasks ORDER BY id")
        .fetch_all(pool)
        .await?;
    Ok(rows
        .into_iter()
        .map(|(id, title)| Task { id, title })
        .collect())
}

/// Read the generated ID from the same statement that inserted the row.
pub async fn insert(pool: &SqlitePool, title: String) -> Result<Task, sqlx::Error> {
    let result = sqlx::query("INSERT INTO tasks (title) VALUES (?)")
        .bind(&title)
        .execute(pool)
        .await?;
    Ok(Task {
        id: result.last_insert_rowid(),
        title,
    })
}
