use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::Serialize;
use serde::de::DeserializeOwned;
use tauri::{AppHandle, Manager};

use crate::error::{AppError, AppResult, ErrorCode};
use crate::platform::private_files;

static WRITING: Mutex<()> = Mutex::new(());

pub fn data_dir(app: &AppHandle, subdir: &str) -> Option<PathBuf> {
    let dir = app.path().app_data_dir().ok()?.join(subdir);
    private_files::create_dir(&dir).ok()?;
    Some(dir)
}

fn data_file(app: &AppHandle, name: &str) -> Option<PathBuf> {
    Some(data_dir(app, "")?.join(name))
}

pub fn exists(app: &AppHandle, name: &str) -> bool {
    data_file(app, name).is_some_and(|path| path.exists())
}

pub fn load<T: DeserializeOwned + Default>(app: &AppHandle, name: &str) -> T {
    data_file(app, name).map(|path| load_from(&path)).unwrap_or_default()
}

pub fn save<T: Serialize>(app: &AppHandle, name: &str, value: &T) -> AppResult<()> {
    let path = data_file(app, name).ok_or(ErrorCode::StorageFailed)?;
    let json = serde_json::to_vec(value).map_err(storage_error)?;
    write_private(&path, &json).map_err(storage_error)
}

fn storage_error(error: impl ToString) -> AppError {
    AppError::with_detail(ErrorCode::StorageFailed, error)
}

fn load_from<T: DeserializeOwned + Default>(path: &Path) -> T {
    let Ok(json) = fs::read(path) else {
        return T::default();
    };
    serde_json::from_slice(&json).unwrap_or_else(|error| {
        eprintln!("DevKit: {} is unreadable, keeping a copy ({error})", path.display());
        let _ = fs::rename(path, path.with_extension("damaged.json"));
        T::default()
    })
}

/// Replaces the file in one step, so a crash or power loss leaves the old or the new version, never half of one.
pub fn write_private(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let _guard = WRITING.lock().unwrap();
    let temporary = path.with_extension("tmp");
    let mut file = private_files::create_file(&temporary)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    fs::rename(&temporary, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_a_file_without_leaving_anything_behind() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("clipboard.json");
        write_private(&path, b"[1]").unwrap();
        write_private(&path, b"[2]").unwrap();

        assert_eq!(load_from::<Vec<u8>>(&path), [2]);
        assert_eq!(fs::read_dir(&root).unwrap().count(), 1);
    }

    #[test]
    fn a_damaged_file_is_set_aside_instead_of_overwritten() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("clipboard.json");
        fs::write(&path, b"{\"items\": [").unwrap();

        assert_eq!(load_from::<Vec<u8>>(&path), Vec::<u8>::new());
        assert!(!path.exists());
        assert_eq!(fs::read(root.path().join("clipboard.damaged.json")).unwrap(), b"{\"items\": [");
    }

    #[test]
    fn a_missing_file_loads_the_default() {
        let root = tempfile::tempdir().unwrap();
        assert_eq!(load_from::<Vec<u8>>(&root.path().join("missing.json")), Vec::<u8>::new());
    }
}
