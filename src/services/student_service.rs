use crate::models::student::Student;
use std::error::Error;
use std::path::Path;
use csv::Writer;
use umya_spreadsheet::{new_file, writer};

pub struct StudentService;

impl StudentService {
    // CSV export - writes to given path
    pub fn export_to_csv(students: &[Student], path: &str) -> Result<(), Box<dyn Error>> {
        let mut wtr = Writer::from_path(path)?;
        // header
        wtr.write_record(&["ID", "Name", "Email", "Enrollment Date"])?;
        for s in students {
            wtr.write_record(&[
                s.id.to_string(),
                s.name.clone(),
                s.email.clone(),
                s.enrollment_date.to_string(),
            ])?;
        }
        wtr.flush()?;
        Ok(())
    }

    // Excel export - writes to given path
    pub fn export_to_excel(students: &[Student], path: &str) -> Result<(), Box<dyn Error>> {
        let mut book = new_file();
        let sheet = book.get_sheet_by_name_mut("Sheet1").unwrap();

        // headers (row=1)
        sheet
            .get_cell_by_column_and_row_mut(1, 1)
            .set_value("ID");
        sheet
            .get_cell_by_column_and_row_mut(2, 1)
            .set_value("Name");
        sheet
            .get_cell_by_column_and_row_mut(3, 1)
            .set_value("Email");
        sheet
            .get_cell_by_column_and_row_mut(4, 1)
            .set_value("Enrollment Date");

        // data rows (start from row 2)
        for (i, s) in students.iter().enumerate() {
            let row_u32 = (i + 2) as u32;
            sheet
                .get_cell_by_column_and_row_mut(1, row_u32)
                .set_value(s.id.to_string());
            sheet
                .get_cell_by_column_and_row_mut(2, row_u32)
                .set_value(s.name.clone());
            sheet
                .get_cell_by_column_and_row_mut(3, row_u32)
                .set_value(s.email.clone());
            sheet
                .get_cell_by_column_and_row_mut(4, row_u32)
                .set_value(s.enrollment_date.to_string());
        }

        let p = Path::new(path);
        writer::xlsx::write(&book, p)
            .map_err(|e| -> Box<dyn Error> { Box::from(format!("Excel write error: {:?}", e)) })?;
        Ok(())
    }
}
