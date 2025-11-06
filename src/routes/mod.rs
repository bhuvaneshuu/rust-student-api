pub mod student_routes;

// Re-export the function so main.rs can access it as `routes::create_routes`
pub use student_routes::create_routes;
