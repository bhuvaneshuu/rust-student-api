use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use chrono::NaiveDateTime;

#[derive(Serialize, FromRow)]
pub struct Student {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub age: i32,
    pub department: String,
    pub created_by: String,
    pub created_at: NaiveDateTime,
    pub image_path: Option<String>,
}

#[derive(Deserialize)]
pub struct NewStudent {
    pub name: String,
    pub email: String,
    pub age: i32,
    pub department: String,
    pub created_by: String,
}
