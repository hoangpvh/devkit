use std::ffi::c_void;
use std::ptr;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

use super::selection;
use crate::panel;

pub const KEYLOCK_WINDOW: &str = "keylock";
const CHANGED_EVENT: &str = "keylock://changed";
const MIN_LOCK_SECS: u64 = 10;
const MAX_LOCK_SECS: u64 = 10 * 60;

type CFTypeRef = *const c_void;
type CGEventRef = *mut c_void;
type TapCallback = extern "C" fn(*mut c_void, u32, CGEventRef, *mut c_void) -> CGEventRef;

const SESSION_EVENT_TAP: u32 = 1;
const HEAD_INSERT: u32 = 0;
const TAP_OPTION_DEFAULT: u32 = 0;
const KEY_DOWN: u32 = 10;
const KEY_UP: u32 = 11;
const FLAGS_CHANGED: u32 = 12;
// Media, brightness and volume keys arrive as NX_SYSDEFINED events.
const SYSTEM_DEFINED: u32 = 14;
const TAP_DISABLED_BY_TIMEOUT: u32 = 0xFFFF_FFFE;
const TAP_DISABLED_BY_USER_INPUT: u32 = 0xFFFF_FFFF;

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGEventTapCreate(
        tap: u32,
        place: u32,
        options: u32,
        events_of_interest: u64,
        callback: TapCallback,
        user_info: *mut c_void,
    ) -> CFTypeRef;
    fn CGEventTapEnable(tap: CFTypeRef, enable: bool);
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    static kCFRunLoopCommonModes: CFTypeRef;
    fn CFMachPortCreateRunLoopSource(allocator: CFTypeRef, port: CFTypeRef, order: isize) -> CFTypeRef;
    fn CFMachPortInvalidate(port: CFTypeRef);
    fn CFRunLoopGetMain() -> CFTypeRef;
    fn CFRunLoopAddSource(run_loop: CFTypeRef, source: CFTypeRef, mode: CFTypeRef);
    fn CFRunLoopRemoveSource(run_loop: CFTypeRef, source: CFTypeRef, mode: CFTypeRef);
    fn CFRelease(object: CFTypeRef);
}

struct Tap {
    port: usize,
    source: usize,
}

static ACTIVE_PORT: Mutex<usize> = Mutex::new(0);

extern "C" fn swallow_keys(_proxy: *mut c_void, event_type: u32, event: CGEventRef, _info: *mut c_void) -> CGEventRef {
    if event_type == TAP_DISABLED_BY_TIMEOUT || event_type == TAP_DISABLED_BY_USER_INPUT {
        let port = *ACTIVE_PORT.lock().unwrap();
        if port != 0 {
            unsafe { CGEventTapEnable(port as CFTypeRef, true) };
        }
        return event;
    }
    ptr::null_mut()
}

fn install_tap() -> Option<Tap> {
    let mask =
        [KEY_DOWN, KEY_UP, FLAGS_CHANGED, SYSTEM_DEFINED].iter().fold(0u64, |mask, event_type| mask | 1 << event_type);
    unsafe {
        let port =
            CGEventTapCreate(SESSION_EVENT_TAP, HEAD_INSERT, TAP_OPTION_DEFAULT, mask, swallow_keys, ptr::null_mut());
        if port.is_null() {
            return None;
        }
        let source = CFMachPortCreateRunLoopSource(ptr::null(), port, 0);
        CFRunLoopAddSource(CFRunLoopGetMain(), source, kCFRunLoopCommonModes);
        CGEventTapEnable(port, true);
        *ACTIVE_PORT.lock().unwrap() = port as usize;
        Some(Tap { port: port as usize, source: source as usize })
    }
}

fn remove_tap(tap: Tap) {
    *ACTIVE_PORT.lock().unwrap() = 0;
    unsafe {
        let port = tap.port as CFTypeRef;
        let source = tap.source as CFTypeRef;
        CGEventTapEnable(port, false);
        CFRunLoopRemoveSource(CFRunLoopGetMain(), source, kCFRunLoopCommonModes);
        CFMachPortInvalidate(port);
        CFRelease(source);
        CFRelease(port);
    }
}

#[derive(Default)]
pub struct KeylockState {
    tap: Mutex<Option<Tap>>,
    unlocks_at_ms: Mutex<Option<u64>>,
    generation: AtomicU64,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct KeylockStatus {
    locked: bool,
    unlocks_at_ms: Option<u64>,
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis() as u64)
}

fn status(state: &KeylockState) -> KeylockStatus {
    let unlocks_at_ms = *state.unlocks_at_ms.lock().unwrap();
    KeylockStatus { locked: unlocks_at_ms.is_some(), unlocks_at_ms }
}

fn announce(app: &AppHandle) {
    let _ = app.emit(CHANGED_EVENT, status(&app.state::<KeylockState>()));
}

fn on_main_thread<T: Send + 'static>(app: &AppHandle, task: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    if objc2::MainThreadMarker::new().is_some() {
        return Some(task());
    }
    let (sender, receiver) = std::sync::mpsc::channel();
    app.run_on_main_thread(move || {
        let _ = sender.send(task());
    })
    .ok()?;
    receiver.recv().ok()
}

fn unlock(app: &AppHandle) {
    let state = app.state::<KeylockState>();
    state.generation.fetch_add(1, Ordering::SeqCst);
    *state.unlocks_at_ms.lock().unwrap() = None;
    if let Some(tap) = state.tap.lock().unwrap().take() {
        on_main_thread(app, move || remove_tap(tap));
    }
    if let Some(window) = app.get_webview_window(KEYLOCK_WINDOW) {
        let _ = window.hide();
    }
    announce(app);
}

#[tauri::command]
pub async fn keylock_lock(app: AppHandle, seconds: u64) -> Result<KeylockStatus, String> {
    if !selection::has_permission() {
        return Err("Cần quyền Trợ năng để khoá bàn phím".into());
    }
    let state = app.state::<KeylockState>();
    if state.tap.lock().unwrap().is_none() {
        let tap = on_main_thread(&app, install_tap)
            .flatten()
            .ok_or("macOS không cho chặn bàn phím, kiểm tra lại quyền Trợ năng")?;
        *state.tap.lock().unwrap() = Some(tap);
    }

    let duration = Duration::from_secs(seconds.clamp(MIN_LOCK_SECS, MAX_LOCK_SECS));
    let generation = state.generation.fetch_add(1, Ordering::SeqCst) + 1;
    *state.unlocks_at_ms.lock().unwrap() = Some(now_ms() + duration.as_millis() as u64);

    if let Some(window) = app.get_webview_window(KEYLOCK_WINDOW) {
        let _ = window.center();
        panel::present(&app, &window);
    }
    announce(&app);

    let timer_app = app.clone();
    thread::spawn(move || {
        thread::sleep(duration);
        if timer_app.state::<KeylockState>().generation.load(Ordering::SeqCst) == generation {
            unlock(&timer_app);
        }
    });
    Ok(status(&state))
}

#[tauri::command]
pub fn keylock_unlock(app: AppHandle) {
    unlock(&app);
}

#[tauri::command]
pub fn keylock_status(state: State<KeylockState>) -> KeylockStatus {
    status(&state)
}
