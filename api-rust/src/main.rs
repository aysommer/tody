//! HTTP entry point for Tody.

use std::{env, error::Error};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let addr = env::var("TODY_ADDR").unwrap_or_else(|_| "127.0.0.1:3000".into());
    let listener = TcpListener::bind(addr).await?;
    println!("Listening on {}", listener.local_addr()?);
    axum::serve(listener, axum::Router::new()).await?;
    Ok(())
}
