use std::ffi::c_void;
use std::ptr;
use std::sync::Mutex;

use tauri::AppHandle;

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

pub struct KeyboardBlock {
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

fn install_tap() -> Option<KeyboardBlock> {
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
        Some(KeyboardBlock { port: port as usize, source: source as usize })
    }
}

fn remove_tap(tap: KeyboardBlock) {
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

pub fn block(app: &AppHandle) -> Option<KeyboardBlock> {
    on_main_thread(app, install_tap).flatten()
}

pub fn release(app: &AppHandle, block: KeyboardBlock) {
    on_main_thread(app, move || remove_tap(block));
}
