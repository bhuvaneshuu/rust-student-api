use axum::{
    extract::{Multipart, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use sqlx::PgPool;
use crate::services::student_service::insert_student;
use crate::models::student::Student;

pub async fn upload_excel_handler(
    State(pool): State<PgPool>,
    mut multipart: Multipart,
) -> impl IntoResponse {
    while let Some(field) = multipart.next_field().await.unwrap() {
        let file_name = field.file_name().unwrap_or("students.xlsx").to_string();
        let data = field.bytes().await.unwrap();

        // Parse CSV/XLSX here and call insert_student
        let student = Student {
            name: "Test".to_string(),
            email: "test@example.com".to_string(),
            roll_number: "123".to_string(),
            class: "A".to_string(),
        };

        insert_student(&pool, student).await.unwrap();
    }

    (StatusCode::OK, Json("File uploaded successfully"))
}
