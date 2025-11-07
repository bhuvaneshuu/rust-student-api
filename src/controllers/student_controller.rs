use axum::{
    extract::State,
    http::{header, StatusCode},
    response::{IntoResponse, Json},
};
use crate::{AppState, repositories::student_repository, services::student_service::StudentService};
use std::fs;

// ✅ Get all students (returns JSON)
pub async fn get_students(State(state): State<AppState>) -> impl IntoResponse {
    match student_repository::get_all_students(&state.db).await {
        Ok(students) => (StatusCode::OK, Json(students)).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Error fetching students: {:?}", e),
        )
            .into_response(),
    }
}

// ✅ Download CSV directly
pub async fn download_csv(State(state): State<AppState>) -> impl IntoResponse {
    match student_repository::get_all_students(&state.db).await {
        Ok(students) => {
            if let Err(e) = StudentService::export_to_csv(&students, "students.csv") {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    format!("CSV export failed: {:?}", e),
                )
                    .into_response();
            }

            match fs::read("students.csv") {
                Ok(csv_bytes) => (
                    [
                        (header::CONTENT_TYPE, "text/csv; charset=utf-8"),
                        (header::CONTENT_DISPOSITION, "attachment; filename=\"students.csv\""),
                    ],
                    csv_bytes,
                )
                    .into_response(),
                Err(_) => (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "File created but failed to read for response.",
                )
                    .into_response(),
            }
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Error fetching students: {:?}", e),
        )
            .into_response(),
    }
}

// ✅ Download Excel directly
pub async fn download_excel(State(state): State<AppState>) -> impl IntoResponse {
    match student_repository::get_all_students(&state.db).await {
        Ok(students) => {
            if let Err(e) = StudentService::export_to_excel(&students, "students.xlsx") {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    format!("Excel export failed: {:?}", e),
                )
                    .into_response();
            }

            match fs::read("students.xlsx") {
                Ok(excel_bytes) => (
                    [
                        (
                            header::CONTENT_TYPE,
                            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
                        ),
                        (header::CONTENT_DISPOSITION, "attachment; filename=\"students.xlsx\""),
                    ],
                    excel_bytes,
                )
                    .into_response(),
                Err(_) => (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "File created but failed to read for response.",
                )
                    .into_response(),
            }
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Error fetching students: {:?}", e),
        )
            .into_response(),
    }
}
