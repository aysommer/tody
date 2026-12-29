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
    pub completed: bool,
    pub due_date: Option<String>,
    pub priority: String,
}

type Row = (i64, String, bool, Option<String>, String);

impl From<Row> for Task {
    fn from((id, title, completed, due_date, priority): Row) -> Self {
        Self {
            id,
            title,
            completed,
            due_date,
            priority,
        }
    }
}

/// Upgrade the original two-column table once. An empty migrated list stays empty.
pub async fn open(path: &Path) -> Result<SqlitePool, sqlx::Error> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let options = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true);
    let pool = SqlitePool::connect_with(options).await?;
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let version: i64 = sqlx::query_scalar("PRAGMA user_version")
        .fetch_one(&mut *tx)
        .await?;
    if version == 0 {
        sqlx::raw_sql(include_str!("migration.sql"))
            .execute(&mut *tx)
            .await?;
        let empty: bool = sqlx::query_scalar("SELECT NOT EXISTS(SELECT 1 FROM tasks)")
            .fetch_one(&mut *tx)
            .await?;
        if empty {
            for (position, title) in STARTER_TASKS.iter().enumerate() {
                sqlx::query("INSERT INTO tasks (title,position) VALUES (?,?)")
                    .bind(title)
                    .bind(position as i64)
                    .execute(&mut *tx)
                    .await?;
            }
        }
    }
    tx.commit().await?;
    Ok(pool)
}

pub async fn list(pool: &SqlitePool) -> Result<Vec<Task>, sqlx::Error> {
    let rows = sqlx::query_as::<_, Row>(
        "SELECT id,title,completed,due_date,priority FROM tasks ORDER BY position,id",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(Task::from).collect())
}

/// Append new rows and update only the fields supplied in a patch.
pub(crate) async fn save(
    pool: &SqlitePool,
    id: Option<i64>,
    input: crate::Changes,
) -> Result<Task, sqlx::Error> {
    let row = if let Some(id) = id {
        sqlx::query_as::<_, Row>(
            "UPDATE tasks SET title=COALESCE(?,title), completed=COALESCE(?,completed),
            due_date=CASE WHEN ? THEN ? ELSE due_date END, priority=COALESCE(?,priority)
            WHERE id=? RETURNING id,title,completed,due_date,priority",
        )
        .bind(input.title)
        .bind(input.completed)
        .bind(input.due_date.is_some())
        .bind(input.due_date.flatten())
        .bind(input.priority)
        .bind(id)
        .fetch_one(pool)
        .await?
    } else {
        sqlx::query_as::<_, Row>(
            "INSERT INTO tasks (title,completed,due_date,priority,position)
            VALUES (?,?,?,COALESCE(?,'not_urgent'),(SELECT COALESCE(MAX(position),-1)+1 FROM tasks))
            RETURNING id,title,completed,due_date,priority",
        )
        .bind(input.title)
        .bind(input.completed.unwrap_or(false))
        .bind(input.due_date.flatten())
        .bind(input.priority)
        .fetch_one(pool)
        .await?
    };
    Ok(row.into())
}

pub async fn delete(pool: &SqlitePool, id: i64) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM tasks WHERE id=? RETURNING id")
        .bind(id)
        .fetch_one(pool)
        .await?;
    Ok(())
}

/// Reject stale or incomplete permutations before changing any positions.
pub async fn reorder(pool: &SqlitePool, ids: &[i64]) -> Result<bool, sqlx::Error> {
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let current: Vec<i64> = sqlx::query_scalar("SELECT id FROM tasks ORDER BY id")
        .fetch_all(&mut *tx)
        .await?;
    let mut sorted = ids.to_vec();
    sorted.sort_unstable();
    if sorted != current {
        tx.rollback().await?;
        return Ok(false);
    }
    for (position, id) in ids.iter().enumerate() {
        sqlx::query("UPDATE tasks SET position=? WHERE id=?")
            .bind(position as i64)
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(true)
}
