use std::ffi::c_void;
use std::thread;
use std::time::Duration;

const HID_SYSTEM_STATE: i32 = 1;
const HID_EVENT_TAP: u32 = 0;
const COMMAND_FLAG: u64 = 0x0010_0000;
const V_KEY_CODE: u16 = 9;
const C_KEY_CODE: u16 = 8;
// The target app needs a moment to become frontmost again after DevKit hides,
// otherwise the synthetic ⌘V lands in DevKit itself.
const REFOCUS_DELAY: Duration = Duration::from_millis(150);

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGEventSourceCreate(state: i32) -> *mut c_void;
    fn CGEventCreateKeyboardEvent(source: *mut c_void, key_code: u16, key_down: bool) -> *mut c_void;
    fn CGEventSetFlags(event: *mut c_void, flags: u64);
    fn CGEventPost(tap: u32, event: *mut c_void);
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFRelease(object: *const c_void);
}

pub fn paste_into_frontmost_app_soon() {
    thread::spawn(|| {
        thread::sleep(REFOCUS_DELAY);
        send_command_key(V_KEY_CODE);
    });
}

pub fn send_copy() {
    send_command_key(C_KEY_CODE);
}

fn send_command_key(key_code: u16) {
    unsafe {
        let source = CGEventSourceCreate(HID_SYSTEM_STATE);
        for key_down in [true, false] {
            let event = CGEventCreateKeyboardEvent(source, key_code, key_down);
            if event.is_null() {
                continue;
            }
            CGEventSetFlags(event, COMMAND_FLAG);
            CGEventPost(HID_EVENT_TAP, event);
            CFRelease(event);
        }
        if !source.is_null() {
            CFRelease(source);
        }
    }
}
