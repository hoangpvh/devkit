use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

use super::apps::display_name;
use super::process::without_extension;
use crate::modules::system::MemoryPressure;

const HIGH_MEMORY_LOAD: u32 = 85;
const VERY_HIGH_MEMORY_LOAD: u32 = 95;

pub fn system_drive() -> &'static Path {
    static DRIVE: LazyLock<PathBuf> =
        LazyLock::new(|| std::env::var("SystemDrive").map_or("C:\\".into(), |drive| format!("{drive}\\").into()));
    &DRIVE
}

/// Windows lists the time it spends idle as process 0.
pub fn counts_as_process(pid: u32) -> bool {
    pid != 0
}

/// sysinfo already leaves out virtual and disconnected adapters on Windows.
pub fn counts_as_network(_interface: &str) -> bool {
    true
}

/// sysinfo gives an empty path when Windows does not say where a program lives.
pub fn app_name(executable: Option<&Path>, process_name: &str) -> String {
    let known = executable.filter(|path| !path.as_os_str().is_empty());
    known.map_or_else(|| without_extension(process_name).to_owned(), display_name)
}

/// Windows has no pressure level of its own, so this follows the share of memory in use.
pub fn memory_pressure() -> MemoryPressure {
    let mut status = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    match unsafe { GlobalMemoryStatusEx(&mut status) } {
        Ok(()) => pressure_at(status.dwMemoryLoad),
        Err(_) => MemoryPressure::Normal,
    }
}

fn pressure_at(percent_used: u32) -> MemoryPressure {
    match percent_used {
        VERY_HIGH_MEMORY_LOAD.. => MemoryPressure::Critical,
        HIGH_MEMORY_LOAD.. => MemoryPressure::Warning,
        _ => MemoryPressure::Normal,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn processes_of_one_program_share_its_name() {
        let explorer = Path::new(&std::env::var("SystemRoot").unwrap()).join("explorer.exe");
        assert_eq!(app_name(Some(&explorer), "explorer.exe"), "Windows Explorer");
        assert_eq!(app_name(None, "MsMpEng.exe"), "MsMpEng");
        assert_eq!(app_name(Some(Path::new("")), "Registry"), "Registry");
    }

    #[test]
    fn pressure_follows_memory_use() {
        assert_eq!(pressure_at(84), MemoryPressure::Normal);
        assert_eq!(pressure_at(85), MemoryPressure::Warning);
        assert_eq!(pressure_at(100), MemoryPressure::Critical);
    }

    #[test]
    fn the_system_drive_exists() {
        assert!(system_drive().is_dir());
    }
}
