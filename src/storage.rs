use std::fs;
use std::path::PathBuf;
use crate::model::AppData;

fn get_data_path() -> PathBuf {
    let mut path = dirs::home_dir().expect("Could not find home directory");
    path.push(".rustchain_data.json");
    path
}

pub fn load_data() -> AppData {
    let path = get_data_path();

    if !path.exists() {
        return AppData::new();
    }

    let contents = fs::read_to_string(&path)
        .expect("Failed to read data file");

    serde_json::from_str(&contents)
        .unwrap_or_else(|_| AppData::new())
}

pub fn save_data(data: &AppData) {
    let path = get_data_path();

    let contents = serde_json::to_string_pretty(data)
        .expect("Failed to serialize data");

    fs::write(&path, contents)
        .expect("Failed to write data file");
}