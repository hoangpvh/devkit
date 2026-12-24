use tauri::AppHandle;
use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{CallNextHookEx, HC_ACTION, WH_KEYBOARD_LL, WM_KEYDOWN, WM_SYSKEYDOWN};

use super::hook_thread::HookThread;

pub struct KeyboardBlock(HookThread);

pub fn block(_app: &AppHandle) -> Option<KeyboardBlock> {
    HookThread::start(&[(WH_KEYBOARD_LL, Some(swallow_presses))], || {}).map(KeyboardBlock)
}

pub fn release(_app: &AppHandle, block: KeyboardBlock) {
    block.0.stop();
}

// Releases pass through: a key held when the lock starts would otherwise stay pressed afterwards.
unsafe extern "system" fn swallow_presses(code: i32, message: WPARAM, data: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 && matches!(message.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN) {
        return LRESULT(1);
    }
    unsafe { CallNextHookEx(None, code, message, data) }
}
