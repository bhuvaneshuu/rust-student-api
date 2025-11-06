use axum::{
    extract::{Multipart, State},
    routing::post,
    Router, Json, response::IntoResponse, http::StatusCode,
    serve,
};
use calamine::{Reader, Xlsx, DataType};
use sqlx::PgPool;
use tempfile::tempdir;
use serde::Serialize;
use std::fs::File;
use std::io::Write;
use std::env;
use tokio::net::TcpListener;

#[derive(Serialize)]
struct ResponseMessage {
    message: String,
}

async fn upload_excel(State(pool): State<PgPool>, mut multipart: Multipart) -> impl IntoResponse {
    while let Some(field) = multipart.next_field().await.unwrap() {
        let file_name = field.file_name().unwrap_or("students.xlsx").to_string();
        let data = field.bytes().await.unwrap();

        let dir = tempdir().unwrap();
        let tmp_path = dir.path().join(&file_name);
        let mut file = File::create(&tmp_path).unwrap();
        file.write_all(&data).unwrap();

        if file_name.ends_with(".xlsx") {
            let mut workbook: Xlsx<_> = calamine::open_workbook(&tmp_path).unwrap();
            if let Some(Ok(range)) = workbook.worksheet_range("Sheet1") {
                for row in range.rows().skip(1) {
                    let name = row.get(0).unwrap_or(&DataType::Empty).to_string();
                    let email = row.get(1).unwrap_or(&DataType::Empty).to_string();
                    let roll_number = row.get(2).unwrap_or(&DataType::Empty).to_string();
                    let class = row.get(3).unwrap_or(&DataType::Empty).to_string();

                    sqlx::query!(
                        "INSERT INTO students (name, email, roll_number, class) VALUES ($1, $2, $3, $4)",
                        name, email, roll_number, class
                    )
                    .execute(&pool)
                    .await
                    .unwrap();
                }
            }
        } else if file_name.ends_with(".csv") {
            let mut reader = csv::Reader::from_reader(&data[..]);
            for result in reader.records() {
                let record = result.unwrap();
                let name = record.get(0).unwrap_or("").to_string();
                let email = record.get(1).unwrap_or("").to_string();
                let roll_number = record.get(2).unwrap_or("").to_string();
                let class = record.get(3).unwrap_or("").to_string();

                sqlx::query!(
                    "INSERT INTO students (name, email, roll_number, class) VALUES ($1, $2, $3, $4)",
                    name, email, roll_number, class
                )
                .execute(&pool)
                .await
                .unwrap();
            }
        }
    }

    (
        StatusCode::OK,
        Json(ResponseMessage {
            message: "File uploaded successfully!".to_string(),
        }),
    )
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let pool = PgPool::connect(&database_url).await.unwrap();

    let app = Router::new()
        .route("/upload", post(upload_excel))
        .with_state(pool);

    // Bind TcpListener manually and pass it to axum::serve
    let listener = TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Server running on http://localhost:3000");

    serve(listener, app.into_make_service()).await.unwrap();
}
