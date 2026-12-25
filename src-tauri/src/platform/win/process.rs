use std::path::{Path, PathBuf};

use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_ACCESS_RIGHTS, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    QueryFullProcessImageNameW,
};
use windows::core::PWSTR;

const MAX_PATH_CHARS: usize = 32_768;

pub struct Process(HANDLE);

impl Process {
    pub fn open(id: u32, rights: PROCESS_ACCESS_RIGHTS) -> windows::core::Result<Self> {
        unsafe { OpenProcess(rights, false, id) }.map(Self)
    }

    pub fn handle(&self) -> HANDLE {
        self.0
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.0) };
    }
}

pub fn executable(id: u32) -> Option<PathBuf> {
    let process = Process::open(id, PROCESS_QUERY_LIMITED_INFORMATION).ok()?;
    let mut path = vec![0u16; MAX_PATH_CHARS];
    let mut length = path.len() as u32;
    unsafe { QueryFullProcessImageNameW(process.handle(), PROCESS_NAME_WIN32, PWSTR(path.as_mut_ptr()), &mut length) }
        .ok()?;
    Some(String::from_utf16_lossy(&path[..length as usize]).into())
}

pub fn without_extension(executable: &str) -> &str {
    strip_exe(Path::new(executable).file_name().and_then(|name| name.to_str()).unwrap_or(executable))
}

pub fn strip_exe(name: &str) -> &str {
    match name.len().checked_sub(4).and_then(|start| name.split_at_checked(start)) {
        Some((stem, extension)) if !stem.is_empty() && extension.eq_ignore_ascii_case(".exe") => stem,
        _ => name,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_executable_of_this_process() {
        assert_eq!(executable(std::process::id()), std::env::current_exe().ok());
    }

    #[test]
    fn drops_only_the_exe_extension() {
        assert_eq!(without_extension(r"C:\Program Files\nodejs\node.exe"), "node");
        assert_eq!(without_extension("Code.EXE"), "Code");
        assert_eq!(without_extension("System"), "System");
        assert_eq!(without_extension("python3.12"), "python3.12");
        assert_eq!(without_extension("ắn.exe"), "ắn");
    }
}
