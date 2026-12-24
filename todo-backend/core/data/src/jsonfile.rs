use serde_json::{Map, Value};
use std::fs::{File, OpenOptions};
use std::io::Read;

pub fn get_all(filepath: &str) -> Map<String, Value> {
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(true)
        .open(filepath)
        .expect("Failed to open JSON file");

    let mut contents = String::new();
    file.read_to_string(&mut contents)
        .expect("Failed to read JSON file");

    if contents.trim().is_empty() {
        return Map::new();
    }

    serde_json::from_str(&contents).unwrap_or_else(|_| Map::new())
}

pub fn save_all(filepath: &str, state: &Map<String, Value>) {
    let file = File::create(filepath).expect("Failed to create JSON file");
    serde_json::to_writer_pretty(file, state).expect("Failed to write JSON file");
}

pub fn get_item(file_path: &str, title: &str) -> Option<Value> {
    let state = get_all(file_path);
    state.get(title).cloned()
}

pub fn save_item(file_path: &str, title: &str, status: Value) {
    let mut state = get_all(file_path);
    state.insert(title.to_string(), status);
    save_all(file_path, &state);
}

pub fn delete_item(file_path: &str, title: &str) {
    let mut state = get_all(file_path);
    state.remove(title);
    save_all(file_path, &state);
}
