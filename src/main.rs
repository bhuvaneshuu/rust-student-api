mod db;
mod models;
mod repositories;
mod services;
mod controllers;
mod routes;

use std::net::SocketAddr;
use anyhow::Result;
use routes::create_routes;

#[tokio::main]
async fn main() -> Result<()> {
    let pool = db::connect().await?;
    let app = create_routes(pool);

    let addr = SocketAddr::from(([127, 0, 0, 1], 4000));
    println!("🚀 Server running at http://{}/students", addr);
    axum::serve(tokio::net::TcpListener::bind(addr).await?, app).await?;
    Ok(())
}
