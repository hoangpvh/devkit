use std::mem;
use std::thread;
use std::time::{Duration, Instant};

use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY,
    KEYEVENTF_KEYUP, SendInput, VIRTUAL_KEY, VK_CONTROL, VK_INSERT, VK_LCONTROL, VK_LMENU, VK_LSHIFT, VK_LWIN,
    VK_RCONTROL, VK_RMENU, VK_RSHIFT, VK_RWIN, VK_V,
};

use super::focus;

/// Marks the keys DevKit types itself so its own keyboard hook can ignore them.
pub const SENT_BY_DEVKIT: usize = 0x4445_564B;

const MODIFIER_KEYS: [VIRTUAL_KEY; 8] =
    [VK_LSHIFT, VK_RSHIFT, VK_LCONTROL, VK_RCONTROL, VK_LMENU, VK_RMENU, VK_LWIN, VK_RWIN];
const MODIFIER_WAIT: Duration = Duration::from_millis(700);
const MODIFIER_POLL: Duration = Duration::from_millis(10);

pub fn is_down(key: VIRTUAL_KEY) -> bool {
    unsafe { GetAsyncKeyState(i32::from(key.0)) < 0 }
}

pub fn paste_into_previous_app() {
    thread::spawn(|| {
        focus::wait_until_handed_back();
        send_with_control(VK_V, KEYBD_EVENT_FLAGS(0));
    });
}

// Ctrl+Insert copies like Ctrl+C, but in a terminal with nothing selected Ctrl+C
// would interrupt the running program.
pub fn send_copy() {
    send_with_control(VK_INSERT, KEYEVENTF_EXTENDEDKEY);
}

fn send_with_control(key: VIRTUAL_KEY, flags: KEYBD_EVENT_FLAGS) {
    release_held_modifiers();
    send(&[
        key_event(VK_CONTROL, KEYBD_EVENT_FLAGS(0)),
        key_event(key, flags),
        key_event(key, flags | KEYEVENTF_KEYUP),
        key_event(VK_CONTROL, KEYEVENTF_KEYUP),
    ]);
}

// Keys still held from the shortcut that got here would turn Ctrl+V into, say, Ctrl+Alt+V.
fn release_held_modifiers() {
    let deadline = Instant::now() + MODIFIER_WAIT;
    while MODIFIER_KEYS.into_iter().any(is_down) && Instant::now() < deadline {
        thread::sleep(MODIFIER_POLL);
    }
    let releases: Vec<INPUT> =
        MODIFIER_KEYS.into_iter().filter(|key| is_down(*key)).map(|key| key_event(key, KEYEVENTF_KEYUP)).collect();
    if !releases.is_empty() {
        send(&releases);
    }
}

fn key_event(key: VIRTUAL_KEY, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT { wVk: key, wScan: 0, dwFlags: flags, time: 0, dwExtraInfo: SENT_BY_DEVKIT },
        },
    }
}

fn send(events: &[INPUT]) {
    unsafe { SendInput(events, mem::size_of::<INPUT>() as i32) };
}
