use std::fs;
use std::path::Path;
use crate::schema::todo::Todo;

pub const FILE_PATH: &str = "data/storage.json"; 

pub fn load_storage() -> Vec<Todo> {
    if !Path::new(FILE_PATH).exists() {
        panic!("Storage is empty");
    }

    let content = fs::read_to_string(FILE_PATH).expect("Failed to read file");
    
    let result:Vec<Todo> = serde_json::from_str(&content).expect("Failed to deserialize");
    
    result
}

pub fn save_data(data: &[Todo]) -> std::io::Result<()> {
    let json = match serde_json::to_string_pretty(data) {
        Ok(data) => data,
        Err(_) => return Err(std::io::Error::other("Failed to serialize file"))
    };

    let write = match  fs::write(FILE_PATH, json) {
        Ok(()) => (),
        Err(_) => return Err(std::io::Error::other("Failed to write file"))
    };

    Ok(write)
}