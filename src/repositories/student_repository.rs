use crate::models::student::Student;
use sqlx::PgPool;
use anyhow::Result;

pub async fn get_all_students(pool: &PgPool) -> Result<Vec<Student>> {
    // Use query_as with FromRow derived on Student
    let students = sqlx::query_as::<_, Student>(
        "SELECT id, name, email, enrollment_date FROM students ORDER BY name",
    )
    .fetch_all(pool)
    .await?;

    Ok(students)
}
