use sqlx::{postgres::PgPoolOptions, PgPool};
use std::env;
use dotenvy::dotenv;

pub async fn establish_connection() -> PgPool {
    // load .env if present
    let _ = dotenv();

    let database_url =
        env::var("DATABASE_URL").expect("DATABASE_URL environment variable must be set");
    PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to connect to Postgres")
}
