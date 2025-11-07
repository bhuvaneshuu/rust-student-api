// use axum::{Router, routing::get};
// use crate::controllers::student_controller;
// use crate::AppState;

// pub fn student_routes() -> Router<AppState> {
//     Router::new()
//         // Fetch students
//         .route("/", get(student_controller::get_students))

//         // Download students as CSV
//         .route("/download/csv", get(student_controller::download_csv))

//         // Download students as Excel
//         .route("/download/excel", get(student_controller::download_excel))
// }

use axum::{Router, routing::get};
use crate::controllers::student_controller;
use crate::AppState;

pub fn student_routes() -> Router<AppState> {
    Router::new()
        // Fetch all students
        .route("/", get(student_controller::get_students))

        // Generate & save CSV and Excel files
        .route("/download/csv", get(student_controller::download_csv))
        .route("/download/excel", get(student_controller::download_excel))

}
