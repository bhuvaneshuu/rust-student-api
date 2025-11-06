use axum::{routing::{get, post}, Router};
use sqlx::PgPool;
use crate::controllers::student_controller::{get_students, create_student};

pub fn create_routes(pool: PgPool) -> Router {
    Router::new()
        .route("/students", get(get_students).post(create_student))
        .with_state(pool)
}
