use crate::models::student::{Student, NewStudent};
use sqlx::PgPool;
use uuid::Uuid;
use chrono::Utc;

pub async fn get_all_students(pool: &PgPool) -> Vec<Student> {
    sqlx::query_as::<_, Student>("SELECT * FROM students ORDER BY created_at DESC")
        .fetch_all(pool)
        .await
        .unwrap()
}

pub async fn insert_student(
    pool: &PgPool,
    student_data: NewStudent,
    image_path: Option<String>,
) -> Result<Student, String> {
    let id = Uuid::new_v4();
    let created_at = Utc::now().naive_utc();

    sqlx::query!(
        "INSERT INTO students (id, name, email, age, department, created_by, created_at, image_path)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
        id,
        student_data.name,
        student_data.email,
        student_data.age,
        student_data.department,
        student_data.created_by,
        created_at,
        image_path
    )
    .execute(pool)
    .await
    .map_err(|e| e.to_string())?;

    Ok(Student {
        id,
        name: student_data.name,
        email: student_data.email,
        age: student_data.age,
        department: student_data.department,
        created_by: student_data.created_by,
        created_at,
        image_path,
    })
}
