use serde::{Deserialize, Serialize};
use serde_json::Value;
use todo_core_data::jsonfile::{
    delete_item, get_all as get_all_raw, get_item, save_item, update_item,
};
use todo_shared::errors::{NanoServiceError, NanoServiceErrorStatus};

#[derive(Debug, Serialize, Deserialize)]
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

pub async fn get_by_name(file_path: &str, name: &str) -> Result<ToDoItemDto, NanoServiceError> {
    let status = get_item(file_path, name)?.ok_or_else(|| {
        NanoServiceError::new(
            format!("item '{name}' not found"),
            NanoServiceErrorStatus::NotFound,
        )
    })?;

    Ok(ToDoItemDto {
        title: name.to_string(),
        status: status.as_str().unwrap_or("UNKNOWN").to_string(),
    })
}

pub async fn create(
    file_path: &str,
    item: ToDoItemDto,
) -> Result<Vec<ToDoItemDto>, NanoServiceError> {
    save_item(file_path, &item.title, Value::String(item.status))?;
    get_all(file_path).await
}

pub async fn update(
    file_path: &str,
    item: ToDoItemDto,
) -> Result<Vec<ToDoItemDto>, NanoServiceError> {
    update_item(file_path, &item.title, Value::String(item.status))?;
    get_all(file_path).await
}

pub async fn delete(file_path: &str, name: &str) -> Result<Vec<ToDoItemDto>, NanoServiceError> {
    delete_item(file_path, name)?;
    get_all(file_path).await
}
