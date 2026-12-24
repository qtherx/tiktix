use serde::Serialize;
use todo_core_data::jsonfile::get_all as get_all_raw;
use todo_shared::errors::NanoServiceError;

#[derive(Debug, Serialize)]
pub struct ToDoItemDto {
    pub title: String,
    pub status: String,
}

pub async fn get_all(file_path: &str) -> Result<Vec<ToDoItemDto>, NanoServiceError> {
    let raw = get_all_raw(file_path)?;
    let items = raw
        .into_iter()
        .map(|(title, status)| ToDoItemDto {
            title,
            status: status.as_str().unwrap_or("UNKNOWN").to_string(),
        })
        .collect();
    Ok(items)
}
