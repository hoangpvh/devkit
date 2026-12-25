use std::cell::RefCell;
use std::sync::Mutex;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::Duration;

use tauri::AppHandle;
use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetDoubleClickTime, VIRTUAL_KEY, VK_CONTROL, VK_LCONTROL, VK_LMENU, VK_LSHIFT, VK_LWIN, VK_MENU, VK_RCONTROL,
    VK_RMENU, VK_RSHIFT, VK_RWIN, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetSystemMetrics, HC_ACTION, KBDLLHOOKSTRUCT, MSLLHOOKSTRUCT, SM_CXDOUBLECLK, WH_KEYBOARD_LL,
    WH_MOUSE_LL, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONDOWN, WM_MOUSEHWHEEL, WM_MOUSEWHEEL,
    WM_RBUTTONDOWN, WM_SYSKEYDOWN,
};

use super::focus;
use super::gestures::{ClickCounter, ClickLimits, Modifiers, selects_text};
use super::hook_thread::HookThread;
use super::keys::{self, SENT_BY_DEVKIT};
use crate::platform::{InputEvent, Point};

type Handler = fn(&AppHandle, InputEvent);

enum RawEvent {
    MouseDown { at: Point, time: Duration },
    MouseUp { at: Point },
    OtherMouse { at: Point },
    Key { key: u16, held: Modifiers },
    Modifiers(Modifiers),
}

static HOOKS: Mutex<Option<HookThread>> = Mutex::new(None);

thread_local! {
    static EVENTS: RefCell<Option<Sender<RawEvent>>> = const { RefCell::new(None) };
}

pub fn set_watching(app: &AppHandle, wanted: bool, on_event: Handler) {
    let mut hooks = HOOKS.lock().unwrap();
    if wanted && hooks.is_none() {
        *hooks = watch(app.clone(), on_event);
    } else if !wanted && let Some(running) = hooks.take() {
        running.stop();
    }
}

fn watch(app: AppHandle, on_event: Handler) -> Option<HookThread> {
    let (sender, events) = mpsc::channel();
    let hooks = HookThread::start(&[(WH_MOUSE_LL, Some(on_mouse)), (WH_KEYBOARD_LL, Some(on_keyboard))], || {
        EVENTS.set(Some(sender));
    })?;
    thread::spawn(move || interpret(events, |event| on_event(&app, event)));
    Some(hooks)
}

/// Ends by itself once the hook thread is gone. Input aimed at DevKit itself is left out.
fn interpret(events: Receiver<RawEvent>, on_event: impl Fn(InputEvent)) {
    let limits = ClickLimits {
        interval: Duration::from_millis(u64::from(unsafe { GetDoubleClickTime() })),
        distance: f64::from(unsafe { GetSystemMetrics(SM_CXDOUBLECLK) }),
    };
    let mut clicks = ClickCounter::default();
    let mut last_modifiers = Modifiers::default();
    for event in events {
        let event = match event {
            RawEvent::MouseDown { at, .. } | RawEvent::MouseUp { at } | RawEvent::OtherMouse { at }
                if focus::devkit_is_under(at) =>
            {
                continue;
            }
            RawEvent::MouseDown { at, time } => {
                clicks.press(at, time, limits);
                InputEvent::MouseDown { at }
            }
            RawEvent::MouseUp { at } => InputEvent::MouseUp { at, multi_click: clicks.is_multi_click() },
            RawEvent::OtherMouse { .. } => InputEvent::Other,
            // A held key repeats, which must not look like pressing it again.
            RawEvent::Modifiers(held) if held == last_modifiers => continue,
            RawEvent::Modifiers(held) => {
                last_modifiers = held;
                if focus::devkit_in_front() {
                    continue;
                }
                InputEvent::ModifiersChanged(held.into())
            }
            RawEvent::Key { .. } if focus::devkit_in_front() => continue,
            RawEvent::Key { key, held } => InputEvent::KeyDown { selects_text: selects_text(key, held) },
        };
        on_event(event);
    }
}

fn pass_on(event: RawEvent) {
    EVENTS.with_borrow(|events| {
        if let Some(events) = events {
            let _ = events.send(event);
        }
    });
}

unsafe extern "system" fn on_mouse(code: i32, message: WPARAM, data: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let mouse = unsafe { &*(data.0 as *const MSLLHOOKSTRUCT) };
        let at = Point { x: f64::from(mouse.pt.x), y: f64::from(mouse.pt.y) };
        match message.0 as u32 {
            WM_LBUTTONDOWN => pass_on(RawEvent::MouseDown { at, time: Duration::from_millis(u64::from(mouse.time)) }),
            WM_LBUTTONUP => pass_on(RawEvent::MouseUp { at }),
            WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_MOUSEWHEEL | WM_MOUSEHWHEEL => pass_on(RawEvent::OtherMouse { at }),
            _ => {}
        }
    }
    unsafe { CallNextHookEx(None, code, message, data) }
}

unsafe extern "system" fn on_keyboard(code: i32, message: WPARAM, data: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let event = unsafe { &*(data.0 as *const KBDLLHOOKSTRUCT) };
        if event.dwExtraInfo != SENT_BY_DEVKIT {
            let key = VIRTUAL_KEY(event.vkCode as u16);
            let pressed = matches!(message.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
            if is_modifier(key) {
                pass_on(RawEvent::Modifiers(modifiers_after(key, pressed)));
            } else if pressed {
                pass_on(RawEvent::Key { key: key.0, held: modifiers_held(keys::is_down) });
            }
        }
    }
    unsafe { CallNextHookEx(None, code, message, data) }
}

fn is_modifier(key: VIRTUAL_KEY) -> bool {
    [
        VK_SHIFT,
        VK_LSHIFT,
        VK_RSHIFT,
        VK_CONTROL,
        VK_LCONTROL,
        VK_RCONTROL,
        VK_MENU,
        VK_LMENU,
        VK_RMENU,
        VK_LWIN,
        VK_RWIN,
    ]
    .contains(&key)
}

// The hook runs before Windows updates its key state, so the key being reported is applied by hand.
fn modifiers_after(changed: VIRTUAL_KEY, pressed: bool) -> Modifiers {
    modifiers_held(|key| if key == changed { pressed } else { keys::is_down(key) })
}

fn modifiers_held(is_down: impl Fn(VIRTUAL_KEY) -> bool) -> Modifiers {
    Modifiers {
        shift: is_down(VK_LSHIFT) || is_down(VK_RSHIFT),
        control: is_down(VK_LCONTROL) || is_down(VK_RCONTROL),
        alt: is_down(VK_LMENU) || is_down(VK_RMENU),
        windows: is_down(VK_LWIN) || is_down(VK_RWIN),
    }
}
