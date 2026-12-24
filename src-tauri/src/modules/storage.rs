use std::fs;
use std::path::PathBuf;

use serde::de::DeserializeOwned;
use serde::Serialize;
use tauri::{AppHandle, Manager};

pub fn data_dir(app: &AppHandle, subdir: &str) -> Option<PathBuf> {
    let dir = app.path().app_data_dir().ok()?.join(subdir);
    fs::create_dir_all(&dir).ok()?;
    Some(dir)
}

fn data_file(app: &AppHandle, name: &str) -> Option<PathBuf> {
    Some(data_dir(app, "")?.join(name))
}

pub fn load<T: DeserializeOwned + Default>(app: &AppHandle, name: &str) -> T {
    data_file(app, name)
        .and_then(|path| fs::read_to_string(path).ok())
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default()
}

pub fn save<T: Serialize>(app: &AppHandle, name: &str, value: &T) {
    let Some(path) = data_file(app, name) else {
        return;
    };
    if let Ok(json) = serde_json::to_string(value) {
        let _ = fs::write(path, json);
    }
}
