//! HTTP entry point for Tody.

use std::{env, error::Error, path::PathBuf};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let addr = env::var("TODY_ADDR").unwrap_or_else(|_| "127.0.0.1:3000".into());
    let db = env::var("TODY_DB").unwrap_or_else(|_| "data/tasks.sqlite3".into());
    let ui = PathBuf::from(env::var("TODY_UI").unwrap_or_else(|_| "frontend/dist".into()));
    if !ui.join("index.html").is_file() {
        return Err(format!("Missing frontend build in {}", ui.display()).into());
    }
    let config =
        std::fs::read_to_string(env::var("TODY_ACCESS").unwrap_or_else(|_| "access.conf".into()))?;
    let access = tody::security::Access::parse(&config)?;
    let docs = env::var("TODY_DOCS").as_deref() == Ok("true");
    let pool = tody::db::open(db.as_ref()).await?;
    let listener = TcpListener::bind(addr).await?;
    println!("Listening on {}", listener.local_addr()?);
    axum::serve(listener, tody::router(pool, ui, access, docs)).await?;
    Ok(())
}
