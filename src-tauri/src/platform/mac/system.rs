use std::ffi::CString;
use std::path::{Component, Path};

use crate::modules::system::MemoryPressure;

const PHYSICAL_INTERFACE_PREFIX: &str = "en";

pub fn system_drive() -> &'static Path {
    Path::new("/")
}

pub fn counts_as_process(_pid: u32) -> bool {
    true
}

pub fn counts_as_network(interface: &str) -> bool {
    interface.starts_with(PHYSICAL_INTERFACE_PREFIX)
}

/// Helpers live inside the bundle of the app they belong to, so they count towards the outermost one.
pub fn app_name(executable: Option<&Path>, process_name: &str) -> String {
    executable.and_then(outermost_app_name).unwrap_or_else(|| process_name.to_owned())
}

fn outermost_app_name(exe: &Path) -> Option<String> {
    exe.components().find_map(|component| match component {
        Component::Normal(part) => part.to_str()?.strip_suffix(".app").map(str::to_owned),
        _ => None,
    })
}

pub fn memory_pressure() -> MemoryPressure {
    let name = CString::new("kern.memorystatus_vm_pressure_level").unwrap();
    let mut level: libc::c_int = 0;
    let mut size = size_of::<libc::c_int>();
    let status =
        unsafe { libc::sysctlbyname(name.as_ptr(), (&raw mut level).cast(), &mut size, std::ptr::null_mut(), 0) };
    match (status, level) {
        (0, 4) => MemoryPressure::Critical,
        (0, 2) => MemoryPressure::Warning,
        _ => MemoryPressure::Normal,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn helpers_belong_to_their_outermost_app() {
        let main = Path::new("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome");
        let helper = Path::new(
            "/Applications/Google Chrome.app/Contents/Frameworks/Google Chrome Framework.framework/Helpers/Google Chrome Helper (Renderer).app/Contents/MacOS/Google Chrome Helper (Renderer)",
        );
        assert_eq!(app_name(Some(main), "Google Chrome"), "Google Chrome");
        assert_eq!(app_name(Some(helper), "Google Chrome Helper (Renderer)"), "Google Chrome");
        assert_eq!(app_name(Some(Path::new("/opt/homebrew/bin/node")), "node"), "node");
        assert_eq!(app_name(None, "launchd"), "launchd");
    }
}
