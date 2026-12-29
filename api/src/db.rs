//! SQLite persistence shared by the HTTP handlers.

use crate::ApiError;
use serde::Serialize;
pub const MAX_TASKS: u32 = 500;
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
    pub version: i64,
    pub title: String,
    pub completed: bool,
    pub due_date: Option<String>,
    pub priority: String,
}

type Row = (i64, String, bool, Option<String>, String, i64);

impl From<Row> for Task {
    fn from((id, title, completed, due_date, priority, version): Row) -> Self {
        Self {
            id,
            title,
            completed,
            due_date,
            priority,
            version,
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
    if version < 2 {
        sqlx::raw_sql("ALTER TABLE tasks ADD COLUMN version INTEGER NOT NULL DEFAULT 1; PRAGMA user_version=2;").execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(pool)
}

pub async fn page(pool: &SqlitePool, limit: u32, offset: u32) -> Result<Vec<Task>, sqlx::Error> {
    let rows = sqlx::query_as::<_, Row>(
        "SELECT id,title,completed,due_date,priority,version FROM tasks ORDER BY position,id LIMIT ? OFFSET ?",
    )
    .bind(limit).bind(offset).fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(Task::from).collect())
}

async fn check_version(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    id: i64,
    version: i64,
) -> Result<(), ApiError> {
    let current: i64 = sqlx::query_scalar("SELECT version FROM tasks WHERE id=?")
        .bind(id)
        .fetch_one(&mut **tx)
        .await?;
    if current != version {
        return Err(ApiError::Conflict);
    }
    Ok(())
}

/// Append new rows and update only the fields supplied in a patch.
pub(crate) async fn save(
    pool: &SqlitePool,
    id: Option<(i64, i64)>,
    input: crate::Changes,
) -> Result<Task, ApiError> {
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let row = if let Some((id, version)) = id {
        check_version(&mut tx, id, version).await?;
        sqlx::query_as::<_, Row>(
            "UPDATE tasks SET version=version+1,title=COALESCE(?,title), completed=COALESCE(?,completed),
            due_date=CASE WHEN ? THEN ? ELSE due_date END, priority=COALESCE(?,priority)
            WHERE id=? RETURNING id,title,completed,due_date,priority,version",
        )
        .bind(input.title)
        .bind(input.completed)
        .bind(input.due_date.is_some())
        .bind(input.due_date.flatten())
        .bind(input.priority)
        .bind(id)
        .fetch_one(&mut *tx)
        .await?
    } else {
        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM tasks")
            .fetch_one(&mut *tx)
            .await?;
        if count >= i64::from(MAX_TASKS) {
            return Err(ApiError::Quota);
        }
        sqlx::query_as::<_, Row>(
            "INSERT INTO tasks (title,completed,due_date,priority,position)
            VALUES (?,?,?,COALESCE(?,'not_urgent'),(SELECT COALESCE(MAX(position),-1)+1 FROM tasks))
            RETURNING id,title,completed,due_date,priority,version",
        )
        .bind(input.title)
        .bind(input.completed.unwrap_or(false))
        .bind(input.due_date.flatten())
        .bind(input.priority)
        .fetch_one(&mut *tx)
        .await?
    };
    tx.commit().await?;
    Ok(row.into())
}

pub(crate) async fn delete(pool: &SqlitePool, id: i64, version: i64) -> Result<(), ApiError> {
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    check_version(&mut tx, id, version).await?;
    sqlx::query("DELETE FROM tasks WHERE id=? RETURNING id")
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}

/// Reject stale or incomplete permutations before changing any positions.
pub async fn reorder(
    pool: &SqlitePool,
    ids: &[i64],
    previous: &[i64],
) -> Result<bool, sqlx::Error> {
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let mut current: Vec<i64> =
        sqlx::query_scalar("SELECT id FROM tasks ORDER BY position,id LIMIT 501")
            .fetch_all(&mut *tx)
            .await?;
    if current != previous {
        return Ok(false);
    }
    current.sort_unstable();
    let mut sorted = ids.to_vec();
    sorted.sort_unstable();
    if sorted != current {
        tx.rollback().await?;
        return Ok(false);
    }
    let start = ids.iter().zip(previous).take_while(|(a, b)| a == b).count();
    let end = ids
        .iter()
        .zip(previous)
        .rposition(|(a, b)| a != b)
        .map_or(start, |i| i + 1);
    let positions: Vec<i64> =
        sqlx::query_scalar("SELECT position FROM tasks ORDER BY position,id LIMIT 501")
            .fetch_all(&mut *tx)
            .await?;
    for position in start..end {
        let id = ids[position];
        if id == previous[position] {
            continue;
        }
        sqlx::query("UPDATE tasks SET position=? WHERE id=?")
            .bind(positions[position])
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(true)
}
