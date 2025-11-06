use sqlx::PgPool;
use anyhow::Result;

pub async fn connect() -> Result<PgPool> {
    let db_url = "postgres://postgres:1234@localhost/studentdata";
    let pool = PgPool::connect(db_url).await?;
    println!("✅ Connected to PostgreSQL");
    Ok(pool)
}

