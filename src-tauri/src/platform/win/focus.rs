use std::sync::atomic::{AtomicIsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use tauri::AppHandle;
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::WindowsAndMessaging::{
    GA_ROOT, GetAncestor, GetClassNameW, GetForegroundWindow, IsWindow, SetForegroundWindow, WindowFromPoint,
};

use super::apps::{app_windows, process_id};
use crate::platform::Point;

const REFOCUS_TIMEOUT: Duration = Duration::from_millis(800);
const REFOCUS_POLL: Duration = Duration::from_millis(15);
// The app regains focus a moment before its text field is ready for keys.
const REFOCUS_SETTLE: Duration = Duration::from_millis(80);
const MAX_CLASS_CHARS: usize = 256;
// Opening DevKit from the tray puts the taskbar in front, which cannot receive a paste.
const TASKBAR_CLASSES: [&str; 5] = [
    "Shell_TrayWnd",
    "Shell_SecondaryTrayWnd",
    "NotifyIconOverflowWindow",
    "TopLevelWindowForOverflowXamlIsland",
    "XamlExplorerHostIslandWindow",
];

static PREVIOUS_WINDOW: AtomicIsize = AtomicIsize::new(0);

/// Notes which window to return to. Call it before showing a DevKit window that takes focus.
pub fn remember() {
    let window = unsafe { GetForegroundWindow() };
    if belongs_to_devkit(window) {
        return;
    }
    let previous = if window.is_invalid() || is_taskbar(window) { frontmost_app_window() } else { Some(window) };
    PREVIOUS_WINDOW.store(previous.map_or(0, |window| window.0 as isize), Ordering::Relaxed);
}

pub fn hand_back(_app: &AppHandle) {
    let window = HWND(PREVIOUS_WINDOW.load(Ordering::Relaxed) as _);
    unsafe {
        if IsWindow(Some(window)).as_bool() {
            let _ = SetForegroundWindow(window);
        }
    }
}

pub fn wait_until_handed_back() {
    let deadline = Instant::now() + REFOCUS_TIMEOUT;
    while devkit_in_front() && Instant::now() < deadline {
        thread::sleep(REFOCUS_POLL);
    }
    thread::sleep(REFOCUS_SETTLE);
}

pub fn devkit_in_front() -> bool {
    belongs_to_devkit(unsafe { GetForegroundWindow() })
}

pub fn is_in_front(window: HWND) -> bool {
    unsafe { GetForegroundWindow() == window }
}

pub fn devkit_is_under(point: Point) -> bool {
    let point = POINT { x: point.x as i32, y: point.y as i32 };
    // The web view inside a DevKit window runs in another process, so ask its top-level window.
    belongs_to_devkit(unsafe { GetAncestor(WindowFromPoint(point), GA_ROOT) })
}

/// Windows lists windows from front to back.
fn frontmost_app_window() -> Option<HWND> {
    app_windows().into_iter().find(|window| !belongs_to_devkit(*window))
}

fn belongs_to_devkit(window: HWND) -> bool {
    process_id(window) == Some(unsafe { GetCurrentProcessId() })
}

fn is_taskbar(window: HWND) -> bool {
    let mut name = [0u16; MAX_CLASS_CHARS];
    let length = unsafe { GetClassNameW(window, &mut name) };
    TASKBAR_CLASSES.contains(&String::from_utf16_lossy(&name[..length as usize]).as_str())
}
