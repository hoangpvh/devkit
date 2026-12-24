use std::fs::{self, DirBuilder, OpenOptions, Permissions};
use std::io::{self, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::Serialize;
use serde::de::DeserializeOwned;
use tauri::{AppHandle, Manager};

use crate::error::{AppError, AppResult, ErrorCode};

const PRIVATE_DIR: u32 = 0o700;
const PRIVATE_FILE: u32 = 0o600;

static WRITING: Mutex<()> = Mutex::new(());

pub fn data_dir(app: &AppHandle, subdir: &str) -> Option<PathBuf> {
    let dir = app.path().app_data_dir().ok()?.join(subdir);
    create_private_dir(&dir).ok()?;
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

fn create_private_dir(dir: &Path) -> io::Result<()> {
    DirBuilder::new().recursive(true).mode(PRIVATE_DIR).create(dir)?;
    fs::set_permissions(dir, Permissions::from_mode(PRIVATE_DIR))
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
    let mut file = OpenOptions::new().write(true).create(true).truncate(true).mode(PRIVATE_FILE).open(&temporary)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    fs::rename(&temporary, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mode(path: &Path) -> u32 {
        fs::metadata(path).unwrap().permissions().mode() & 0o777
    }

    #[test]
    fn files_and_folders_are_readable_only_by_the_user() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("data");
        fs::create_dir(&dir).unwrap();
        fs::set_permissions(&dir, Permissions::from_mode(0o755)).unwrap();

        create_private_dir(&dir).unwrap();
        let path = dir.join("clipboard.json");
        write_private(&path, b"[1]").unwrap();

        assert_eq!(mode(&dir), PRIVATE_DIR);
        assert_eq!(mode(&path), PRIVATE_FILE);
        assert_eq!(load_from::<Vec<u8>>(&path), [1]);
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1, "no temporary file is left behind");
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
