use std::ffi::OsStr;
use std::process::Command;

use serde::Deserialize;
use tauri::path::BaseDirectory;
use tauri::{AppHandle, Manager};

use crate::error::{AppError, AppResult, ErrorCode};

const OPEN: &str = "/usr/bin/open";
const LICENSES: &str = "resources/THIRD-PARTY-LICENSES.txt";
const WEBSITE: &str = env!("CARGO_PKG_HOMEPAGE");
const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub enum ProjectPage {
    Website,
    Privacy,
    Issues,
}

impl ProjectPage {
    fn address(self, website: &str, repository: &str) -> String {
        match self {
            Self::Website => website.to_owned(),
            Self::Privacy => format!("{}/privacy.html", website.trim_end_matches('/')),
            Self::Issues => format!("{}/issues", repository.trim_end_matches('/')),
        }
    }
}

fn open<Argument: AsRef<OsStr>>(arguments: &[Argument]) -> AppResult<()> {
    let failed = |detail: String| AppError::with_detail(ErrorCode::OpenFailed, detail);
    let status = Command::new(OPEN).args(arguments).status().map_err(|error| failed(error.to_string()))?;
    if status.success() { Ok(()) } else { Err(failed(status.to_string())) }
}

#[tauri::command]
pub fn about_has_project_pages() -> bool {
    !WEBSITE.is_empty() && !REPOSITORY.is_empty()
}

#[tauri::command]
pub fn about_open_page(page: ProjectPage) -> AppResult<()> {
    open(&[page.address(WEBSITE, REPOSITORY)])
}

#[tauri::command]
pub fn about_open_licenses(app: AppHandle) -> AppResult<()> {
    let path = app
        .path()
        .resolve(LICENSES, BaseDirectory::Resource)
        .map_err(|error| AppError::with_detail(ErrorCode::OpenFailed, error))?;
    open(&[OsStr::new("-t"), path.as_os_str()])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_page_addresses_with_or_without_a_trailing_slash() {
        for website in ["https://example.com/devkit", "https://example.com/devkit/"] {
            assert_eq!(ProjectPage::Privacy.address(website, ""), "https://example.com/devkit/privacy.html");
        }
        assert_eq!(ProjectPage::Issues.address("", "https://git.example/devkit"), "https://git.example/devkit/issues");
    }
}
