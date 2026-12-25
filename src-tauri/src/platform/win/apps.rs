use std::collections::HashMap;
use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::slice;
use std::sync::{LazyLock, Mutex};

use windows::Win32::Foundation::{HWND, LPARAM, TRUE};
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
use windows::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumChildWindows, EnumWindows, GW_OWNER, GWL_EXSTYLE, GetForegroundWindow, GetWindow, GetWindowLongW,
    GetWindowTextLengthW, GetWindowThreadProcessId, IsWindowVisible, WS_EX_TOOLWINDOW,
};
use windows::core::{BOOL, HSTRING, w};

use super::process::{executable, strip_exe, without_extension};
use crate::platform::AppInfo;

pub const PASSWORD_MANAGERS: [(&str, &str); 6] = [
    ("1Password", "1password.exe"),
    ("Bitwarden", "bitwarden.exe"),
    ("Dashlane", "dashlane.exe"),
    ("KeePass", "keepass.exe"),
    ("KeePassXC", "keepassxc.exe"),
    ("Proton Pass", "protonpass.exe"),
];
// Store apps draw inside a window that belongs to this process.
const STORE_APP_FRAME: &str = "applicationframehost.exe";

pub fn frontmost() -> Option<AppInfo> {
    describe(unsafe { GetForegroundWindow() })
}

pub fn running_regular_apps() -> Vec<AppInfo> {
    let mut apps: Vec<AppInfo> = app_windows().into_iter().filter_map(describe).collect();
    apps.sort();
    apps.dedup();
    apps
}

/// The windows Alt+Tab would offer, from front to back.
pub fn app_windows() -> Vec<HWND> {
    unsafe extern "system" fn collect(window: HWND, found: LPARAM) -> BOOL {
        if is_app_window(window) {
            unsafe { &mut *(found.0 as *mut Vec<HWND>) }.push(window);
        }
        TRUE
    }
    let mut windows = Vec::new();
    let _ = unsafe { EnumWindows(Some(collect), LPARAM(&raw mut windows as isize)) };
    windows
}

fn is_app_window(window: HWND) -> bool {
    unsafe {
        IsWindowVisible(window).as_bool()
            && GetWindowTextLengthW(window) > 0
            && GetWindow(window, GW_OWNER).is_err()
            && GetWindowLongW(window, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW.0 == 0
            && !is_cloaked(window)
    }
}

/// Suspended Store apps keep a window that counts as visible but is not on screen.
fn is_cloaked(window: HWND) -> bool {
    let mut cloaked = 0u32;
    let size = size_of_val(&cloaked) as u32;
    let read = unsafe { DwmGetWindowAttribute(window, DWMWA_CLOAKED, (&raw mut cloaked).cast(), size) };
    read.is_ok() && cloaked != 0
}

pub fn process_id(window: HWND) -> Option<u32> {
    let mut process_id = 0;
    unsafe { GetWindowThreadProcessId(window, Some(&mut process_id)) };
    (process_id != 0).then_some(process_id)
}

fn describe(window: HWND) -> Option<AppInfo> {
    let owner = process_id(window)?;
    let app = describe_executable(&executable(owner)?)?;
    if app.bundle_id != STORE_APP_FRAME {
        return Some(app);
    }
    describe_executable(&executable(process_inside_frame(window, owner)?)?)
}

fn process_inside_frame(window: HWND, frame: u32) -> Option<u32> {
    struct Search {
        frame: u32,
        found: Option<u32>,
    }
    unsafe extern "system" fn visit(child: HWND, search: LPARAM) -> BOOL {
        let search = unsafe { &mut *(search.0 as *mut Search) };
        search.found = process_id(child).filter(|id| *id != search.frame);
        search.found.is_none().into()
    }
    let mut search = Search { frame, found: None };
    let _ = unsafe { EnumChildWindows(Some(window), Some(visit), LPARAM(&raw mut search as isize)) };
    search.found
}

fn describe_executable(path: &Path) -> Option<AppInfo> {
    let file = path.file_name()?.to_str()?;
    Some(AppInfo { name: display_name(path), bundle_id: file.to_lowercase() })
}

pub fn display_name(executable: &Path) -> String {
    static NAMES: LazyLock<Mutex<HashMap<PathBuf, String>>> = LazyLock::new(Mutex::default);
    let mut names = NAMES.lock().unwrap();
    if let Some(name) = names.get(executable) {
        return name.clone();
    }
    let file_name = || without_extension(&executable.to_string_lossy()).to_owned();
    let name = product_description(executable).unwrap_or_else(file_name);
    names.insert(executable.to_owned(), name.clone());
    name
}

/// The name Task Manager shows, such as "Google Chrome" for chrome.exe.
fn product_description(path: &Path) -> Option<String> {
    let path = HSTRING::from(path);
    unsafe {
        let size = GetFileVersionInfoSizeW(&path, None);
        if size == 0 {
            return None;
        }
        let mut info = vec![0u8; size as usize];
        GetFileVersionInfoW(&path, None, size, info.as_mut_ptr().cast()).ok()?;

        let translation = query(&info, w!("\\VarFileInfo\\Translation"))?;
        let [language, code_page, ..] = slice::from_raw_parts(translation.0.cast::<u16>(), translation.1 / 2) else {
            return None;
        };
        let field = HSTRING::from(format!("\\StringFileInfo\\{language:04x}{code_page:04x}\\FileDescription"));
        let (text, length) = query(&info, &field)?;
        let description = String::from_utf16_lossy(slice::from_raw_parts(text.cast::<u16>(), length));
        let description = description.trim_end_matches('\0').trim();
        (!description.is_empty()).then(|| strip_exe(description).to_owned())
    }
}

/// The length counts bytes for numbers and characters for text.
unsafe fn query(info: &[u8], field: impl windows::core::Param<windows::core::PCWSTR>) -> Option<(*mut c_void, usize)> {
    let mut value = std::ptr::null_mut();
    let mut length = 0;
    let found = unsafe { VerQueryValueW(info.as_ptr().cast(), field, &mut value, &mut length) };
    (found.as_bool() && !value.is_null() && length > 0).then_some((value, length as usize))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_the_name_people_know_an_app_by() {
        let system = std::env::var("SystemRoot").unwrap();
        let explorer = describe_executable(&Path::new(&system).join("explorer.exe")).unwrap();
        assert_eq!(explorer, AppInfo { name: "Windows Explorer".into(), bundle_id: "explorer.exe".into() });
    }

    #[test]
    fn falls_back_to_the_file_name() {
        let app = describe_executable(Path::new(r"C:\nowhere\MyTool.exe")).unwrap();
        assert_eq!(app, AppInfo { name: "MyTool".into(), bundle_id: "mytool.exe".into() });
    }
}
