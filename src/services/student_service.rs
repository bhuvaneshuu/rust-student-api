use sqlx::PgPool;
use crate::models::student::Student;

pub async fn insert_student(pool: &PgPool, student: Student) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "INSERT INTO students (name, email, roll_number, class) VALUES ($1, $2, $3, $4)",
        student.name,
        student.email,
        student.roll_number,
        student.class
    )
    .execute(pool)
    .await?;

    Ok(())
}
