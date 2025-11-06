use axum::{extract::{State, Multipart}, Json};
use sqlx::PgPool;
use crate::repositories::student_repository;
use crate::services::student_service;
use crate::models::student::Student;

pub async fn get_students(State(pool): State<PgPool>) -> Json<Vec<Student>> {
    let students = student_repository::get_all_students(&pool).await;
    Json(students)
}

pub async fn create_student(
    State(pool): State<PgPool>,
    multipart: Multipart,
) -> Result<Json<Student>, String> {
    let (student_data, image_path) = student_service::parse_student_form(multipart).await?;
    let student = student_repository::insert_student(&pool, student_data, image_path).await?;
    Ok(Json(student))
}
