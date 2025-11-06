use axum::{routing::post, Router};
use sqlx::PgPool;
use crate::controllers::student_controller::upload_excel_handler;

/// Returns a router with student-related routes
pub fn student_routes(pool: PgPool) -> Router {
Router::new()
.route("/upload", post(upload_excel_handler))
.with_state(pool)
}
