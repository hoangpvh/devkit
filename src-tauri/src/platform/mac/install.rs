use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use objc2_foundation::{NSFileManager, NSString, NSURL};
use tauri::{AppHandle, Manager};
use tauri_plugin_autostart::ManagerExt;

use crate::error::{AppError, AppResult, ErrorCode};

const SHELL: &str = "/bin/sh";
// WebKit keeps writing until its processes end, so the data can only go once DevKit has quit.
const DELETE_AFTER_EXIT: &str =
    r#"while /bin/kill -0 "$0" 2>/dev/null; do /bin/sleep 0.2; done; /bin/sleep 1; /bin/rm -rf -- "$@""#;

/// macOS runs apps opened straight from a disk image or the Downloads folder from a read-only copy.
pub fn runs_from_temporary_location(executable: &Path) -> bool {
    let path = executable.to_string_lossy();
    path.starts_with("/Volumes/") || path.contains("/AppTranslocation/")
}

fn enclosing_bundle(executable: &Path) -> Option<&Path> {
    executable.ancestors().find(|path| path.extension().is_some_and(|extension| extension == "app"))
}

/// Every place macOS keeps something for this app, all of them named after its identifier.
fn data_locations(library: &Path, identifier: &str) -> Vec<PathBuf> {
    let is_specific = identifier.split('.').filter(|part| !part.is_empty()).count() >= 3 && !identifier.contains('/');
    if !is_specific {
        return Vec::new();
    }
    [
        format!("Application Support/{identifier}"),
        format!("Caches/{identifier}"),
        format!("HTTPStorages/{identifier}"),
        format!("Preferences/{identifier}.plist"),
        format!("Saved Application State/{identifier}.savedState"),
        format!("WebKit/{identifier}"),
    ]
    .into_iter()
    .map(|location| library.join(location))
    .collect()
}

fn move_to_trash(path: &Path) -> Result<(), String> {
    let url = NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()));
    NSFileManager::defaultManager()
        .trashItemAtURL_resultingItemURL_error(&url, None)
        .map_err(|error| error.localizedDescription().to_string())
}

fn delete_after_exit(locations: &[PathBuf]) -> std::io::Result<()> {
    Command::new(SHELL)
        .args(["-c", DELETE_AFTER_EXIT, &std::process::id().to_string()])
        .args(locations)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(drop)
}

pub fn uninstall(app: AppHandle) -> AppResult<()> {
    let failed = |detail: String| AppError::with_detail(ErrorCode::UninstallFailed, detail);
    let executable = std::env::current_exe().map_err(|error| failed(error.to_string()))?;
    let bundle = enclosing_bundle(&executable).ok_or_else(|| failed("not running from an app bundle".into()))?;
    let library = app.path().home_dir().map_err(|error| failed(error.to_string()))?.join("Library");

    let login_item = app.autolaunch();
    if login_item.is_enabled().unwrap_or(false) {
        login_item.disable().map_err(|error| failed(error.to_string()))?;
    }
    move_to_trash(bundle).map_err(failed)?;
    delete_after_exit(&data_locations(&library, &app.config().identifier))
        .map_err(|error| failed(error.to_string()))?;
    app.exit(0);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognises_copies_that_cannot_be_updated() {
        for path in [
            "/Volumes/DevKit/DevKit.app/Contents/MacOS/devkit",
            "/private/var/folders/x/T/AppTranslocation/ABC/d/DevKit.app/Contents/MacOS/devkit",
        ] {
            assert!(runs_from_temporary_location(Path::new(path)), "{path}");
        }
        assert!(!runs_from_temporary_location(Path::new("/Applications/DevKit.app/Contents/MacOS/devkit")));
    }

    #[test]
    fn finds_the_app_around_the_executable() {
        let executable = Path::new("/Applications/DevKit.app/Contents/MacOS/devkit");
        assert_eq!(enclosing_bundle(executable), Some(Path::new("/Applications/DevKit.app")));
        assert_eq!(enclosing_bundle(Path::new("/code/target/debug/devkit")), None);
    }

    #[test]
    fn only_names_locations_that_belong_to_this_app() {
        let locations = data_locations(Path::new("/Users/me/Library"), "com.example.devkit");
        assert_eq!(locations.len(), 6);
        assert!(locations.iter().all(|path| path.to_string_lossy().contains("com.example.devkit")));
    }

    #[test]
    fn refuses_an_identifier_that_could_reach_other_data() {
        for identifier in ["", "com", "com.example", "..", "com.example.x/../../.."] {
            assert!(data_locations(Path::new("/Users/me/Library"), identifier).is_empty(), "{identifier}");
        }
    }

    #[test]
    fn deletes_only_what_it_was_given_once_the_process_is_gone() {
        let home = tempfile::tempdir().unwrap();
        let (doomed, kept) = (home.path().join("doomed folder"), home.path().join("kept"));
        std::fs::create_dir_all(doomed.join("inside")).unwrap();
        std::fs::create_dir(&kept).unwrap();

        let mut finished = Command::new("/usr/bin/true").spawn().unwrap();
        let pid = finished.id();
        finished.wait().unwrap();
        let status =
            Command::new(SHELL).args(["-c", DELETE_AFTER_EXIT, &pid.to_string()]).arg(&doomed).status().unwrap();

        assert!(status.success());
        assert!(!doomed.exists());
        assert!(kept.exists());
    }
}
