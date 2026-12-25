use serde_json::{Map, Value};
use std::fs::{File, OpenOptions};
use std::io::Read;
use todo_shared::errors::{NanoServiceError, NanoServiceErrorStatus};

pub fn get_all(file_path: &str) -> Result<Map<String, Value>, NanoServiceError> {
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .open(file_path)
        .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))?;

    let mut contents = String::new();
    file.read_to_string(&mut contents)
        .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))?;

    if contents.trim().is_empty() {
        return Ok(Map::new());
    }

    serde_json::from_str(&contents)
        .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))
}

pub fn save_all(file_path: &str, state: &Map<String, Value>) -> Result<(), NanoServiceError> {
    let file = File::create(file_path)
        .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))?;
    serde_json::to_writer_pretty(file, state)
        .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))
}

pub fn get_item(file_path: &str, title: &str) -> Result<Option<Value>, NanoServiceError> {
    let state = get_all(file_path)?;
    Ok(state.get(title).cloned())
}

pub fn save_item(file_path: &str, title: &str, status: Value) -> Result<(), NanoServiceError> {
    let mut state = get_all(file_path)?;
    state.insert(title.to_string(), status);
    save_all(file_path, &state)
}

pub fn update_item(file_path: &str, title: &str, status: Value) -> Result<(), NanoServiceError> {
    let mut state = get_all(file_path)?;
    if !state.contains_key(title) {
        return Err(NanoServiceError::new(
            format!("item '{title}' not found"),
            NanoServiceErrorStatus::NotFound,
        ));
    }
    state.insert(title.to_string(), status);
    save_all(file_path, &state)
}

pub fn delete_item(file_path: &str, title: &str) -> Result<(), NanoServiceError> {
    let mut state = get_all(file_path)?;
    if state.remove(title).is_none() {
        return Err(NanoServiceError::new(
            format!("item '{title}' not found"),
            NanoServiceErrorStatus::NotFound,
        ));
    }
    save_all(file_path, &state)
}
