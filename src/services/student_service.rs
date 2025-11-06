use axum::extract::Multipart;
use tokio::fs;
use uuid::Uuid;
use crate::models::student::NewStudent;

pub async fn parse_student_form(mut multipart: Multipart) -> Result<(NewStudent, Option<String>), String> {
    let mut student_data = NewStudent {
        name: String::new(),
        email: String::new(),
        age: 0,
        department: String::new(),
        created_by: String::new(),
    };
    let mut image_path: Option<String> = None;

    while let Some(field) = multipart.next_field().await.map_err(|e| e.to_string())? {
        let name = field.name().unwrap().to_string();
        if name == "image" {
            let file_name = format!("{}_{}", Uuid::new_v4(), field.file_name().unwrap_or("file.jpg"));
            let file_path = format!("uploads/{}", file_name);
            let data = field.bytes().await.map_err(|e| e.to_string())?;
            fs::create_dir_all("uploads").await.unwrap();
            fs::write(&file_path, &data).await.unwrap();
            image_path = Some(file_path);
        } else {
            let text = field.text().await.map_err(|e| e.to_string())?;
            match name.as_str() {
                "name" => student_data.name = text,
                "email" => student_data.email = text,
                "age" => student_data.age = text.parse::<i32>().unwrap_or(0),
                "department" => student_data.department = text,
                "created_by" => student_data.created_by = text,
                _ => (),
            }
        }
    }

    Ok((student_data, image_path))
}
