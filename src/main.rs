// use axum::{Router};
// use std::net::SocketAddr;
// use sqlx::PgPool;
// use std::env;
// use crate::routes::student_routes::student_routes;

// mod db;
// mod routes;
// mod controllers;
// mod services;
// mod repositories;
// mod models;

// #[derive(Clone)]
// pub struct AppState {
//     pub db: PgPool,
// }

// #[tokio::main]
// async fn main() {
//     dotenvy::dotenv().ok();

//     let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
//     let pool = PgPool::connect(&database_url).await.expect("Failed to connect DB");

//     let state = AppState { db: pool };

//     let app = student_routes().with_state(state);

//     let addr = SocketAddr::from(([127, 0, 0, 1], 8081));
//     println!("🚀 Server running on http://{}", addr);

//     // ✅ Fixed Hyper Server usage for Axum 0.7+
//     axum::serve(tokio::net::TcpListener::bind(addr).await.unwrap(), app)
//         .await
//         .unwrap();
// }



use axum::Router;
use std::net::SocketAddr;
use sqlx::PgPool;
use std::env;
use crate::routes::student_routes::student_routes;

mod db;
mod routes;
mod controllers;
mod services;
mod repositories;
mod models;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
}

#[tokio::main]
async fn main() {
    // Load environment variables
    dotenvy::dotenv().ok();

    // Connect to PostgreSQL
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let pool = PgPool::connect(&database_url)
        .await
        .expect("Failed to connect to database");

    // Shared app state
    let state = AppState { db: pool };

    // Build routes and attach state
    let app = student_routes().with_state(state);

    // Server address
    let addr = SocketAddr::from(([127, 0, 0, 1], 8081));
    println!("🚀 Server running on http://{}", addr);

    // Run Axum server
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
