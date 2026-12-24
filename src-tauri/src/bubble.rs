use std::cell::RefCell;
use std::ptr::NonNull;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_app_kit::{NSEvent, NSEventMask, NSEventModifierFlags, NSEventType, NSRunningApplication};
use objc2_foundation::NSSize;
use tauri::{AppHandle, Manager, PhysicalPosition};

use crate::modules::selection::{self, AxSelection};
use crate::modules::translate::{self, PendingTranslation};
use crate::panel::{self, Anchor};
use crate::{floating, permissions, preferences};

pub const BUBBLE_WINDOW: &str = "bubble";
const DRAG_THRESHOLD_PX: f64 = 6.0;
const MAX_SELECTION_CHARS: usize = 5000;
// Apps update their selection a moment after the mouse or key goes up.
const SELECTION_SETTLE: Duration = Duration::from_millis(80);
const AUTO_HIDE_AFTER: Duration = Duration::from_secs(5);
const REFOCUS_TIMEOUT: Duration = Duration::from_millis(800);
const REFOCUS_POLL: Duration = Duration::from_millis(20);
// Electron apps need a moment after activation before their menu handles ⌘C.
const REFOCUS_SETTLE: Duration = Duration::from_millis(120);
const CURSOR_GAP: NSSize = NSSize::new(10.0, 12.0);
const TEXT_GAP: NSSize = NSSize::new(2.0, 2.0);
const SHIFT_TAP_MAX: Duration = Duration::from_millis(400);
const HOME_KEY: u16 = 115;
const PAGE_UP_KEY: u16 = 116;
const END_KEY: u16 = 119;
const PAGE_DOWN_KEY: u16 = 121;
const LEFT_KEY: u16 = 123;
const RIGHT_KEY: u16 = 124;
const DOWN_KEY: u16 = 125;
const UP_KEY: u16 = 126;

#[derive(Clone, Copy, PartialEq)]
enum SelectedWith {
    Mouse,
    Keyboard,
}

enum Captured {
    Known(String),
    NeedsCopy,
}

struct Offer {
    captured: Captured,
    anchor: Anchor,
}

thread_local! {
    static MONITOR: RefCell<Option<Retained<AnyObject>>> = const { RefCell::new(None) };
}

pub struct BubbleState {
    generation: AtomicU64,
    mouse_down_at: Mutex<Option<PhysicalPosition<f64>>>,
    offer: Mutex<Option<Offer>>,
    shift_pressed_at: Mutex<Option<Instant>>,
    selecting_with_keyboard: AtomicBool,
}

pub fn start(app: &AppHandle) {
    app.manage(BubbleState {
        generation: AtomicU64::new(0),
        mouse_down_at: Mutex::new(None),
        offer: Mutex::new(None),
        shift_pressed_at: Mutex::new(None),
        selecting_with_keyboard: AtomicBool::new(false),
    });
    sync(app);
}

/// Listens to other apps only while the user wants the translate icon and has let DevKit read selected text.
pub fn sync(app: &AppHandle) {
    let wanted = preferences::current(app).watches_selection() && permissions::accessibility_granted();
    let app = app.clone();
    let _ = app.clone().run_on_main_thread(move || {
        MONITOR.with_borrow_mut(|monitor| match (wanted, monitor.is_some()) {
            (true, false) => *monitor = install_monitor(&app),
            (false, true) => {
                remove_monitor(monitor.take());
                hide(&app);
            }
            _ => {}
        });
    });
}

pub fn reinstall(app: &AppHandle) {
    let _ = app.run_on_main_thread(|| MONITOR.with_borrow_mut(|monitor| remove_monitor(monitor.take())));
    sync(app);
}

fn install_monitor(app: &AppHandle) -> Option<Retained<AnyObject>> {
    let app = app.clone();
    let handler = RcBlock::new(move |event: NonNull<NSEvent>| {
        let event = unsafe { event.as_ref() };
        on_global_event(&app, event);
    });
    let mask = NSEventMask::LeftMouseDown
        | NSEventMask::LeftMouseUp
        | NSEventMask::RightMouseDown
        | NSEventMask::KeyDown
        | NSEventMask::FlagsChanged
        | NSEventMask::ScrollWheel;
    NSEvent::addGlobalMonitorForEventsMatchingMask_handler(mask, &handler)
}

fn remove_monitor(monitor: Option<Retained<AnyObject>>) {
    if let Some(monitor) = monitor {
        unsafe { NSEvent::removeMonitor(&monitor) };
    }
}

fn on_global_event(app: &AppHandle, event: &NSEvent) {
    let state = app.state::<BubbleState>();
    if event.r#type() == NSEventType::FlagsChanged {
        on_modifiers_changed(app, event.modifierFlags());
        return;
    }
    *state.shift_pressed_at.lock().unwrap() = None;
    match event.r#type() {
        NSEventType::LeftMouseDown => {
            *state.mouse_down_at.lock().unwrap() = app.cursor_position().ok();
            state.selecting_with_keyboard.store(false, Ordering::Relaxed);
            hide(app);
        }
        NSEventType::LeftMouseUp => {
            let dragged = state
                .mouse_down_at
                .lock()
                .unwrap()
                .take()
                .zip(app.cursor_position().ok())
                .is_some_and(|(down, up)| (down.x - up.x).hypot(down.y - up.y) > DRAG_THRESHOLD_PX);
            let multi_click = event.clickCount() >= 2;
            if dragged || multi_click {
                check_selection_soon(app, SelectedWith::Mouse);
            }
        }
        NSEventType::KeyDown => {
            let characters = event.charactersIgnoringModifiers().map(|characters| characters.to_string());
            let selecting = selects_text(event.keyCode(), characters.as_deref(), event.modifierFlags());
            state.selecting_with_keyboard.store(selecting, Ordering::Relaxed);
            hide(app);
        }
        _ => hide(app),
    }
}

fn on_modifiers_changed(app: &AppHandle, flags: NSEventModifierFlags) {
    let state = app.state::<BubbleState>();
    let mut shift_pressed_at = state.shift_pressed_at.lock().unwrap();
    match ShiftTap::classify(flags) {
        ShiftTap::Pressed if floating::is_visible(app, BUBBLE_WINDOW) => *shift_pressed_at = Some(Instant::now()),
        ShiftTap::Released => {
            let tapped = shift_pressed_at.take().is_some_and(|at| at.elapsed() <= SHIFT_TAP_MAX);
            drop(shift_pressed_at);
            if tapped && floating::is_visible(app, BUBBLE_WINDOW) {
                activate(app);
            } else if state.selecting_with_keyboard.swap(false, Ordering::Relaxed) {
                check_selection_soon(app, SelectedWith::Keyboard);
            }
        }
        _ => *shift_pressed_at = None,
    }
}

fn held_modifiers(flags: NSEventModifierFlags) -> NSEventModifierFlags {
    flags
        & (NSEventModifierFlags::Shift
            | NSEventModifierFlags::Control
            | NSEventModifierFlags::Option
            | NSEventModifierFlags::Command)
}

fn selects_text(key_code: u16, characters: Option<&str>, flags: NSEventModifierFlags) -> bool {
    let held = held_modifiers(flags);
    let moves_cursor =
        matches!(key_code, HOME_KEY | PAGE_UP_KEY | END_KEY | PAGE_DOWN_KEY | LEFT_KEY | RIGHT_KEY | DOWN_KEY | UP_KEY);
    let selects_all = held == NSEventModifierFlags::Command
        && characters.is_some_and(|characters| characters.eq_ignore_ascii_case("a"));
    selects_all || (moves_cursor && held.contains(NSEventModifierFlags::Shift))
}

#[derive(Debug, PartialEq)]
enum ShiftTap {
    Pressed,
    Released,
    Other,
}

impl ShiftTap {
    fn classify(flags: NSEventModifierFlags) -> Self {
        let held = held_modifiers(flags);
        if held == NSEventModifierFlags::Shift {
            Self::Pressed
        } else if held.is_empty() {
            Self::Released
        } else {
            Self::Other
        }
    }
}

fn check_selection_soon(app: &AppHandle, selected_with: SelectedWith) {
    let generation = app.state::<BubbleState>().generation.fetch_add(1, Ordering::SeqCst) + 1;
    let app = app.clone();
    thread::spawn(move || {
        thread::sleep(SELECTION_SETTLE);
        let state = app.state::<BubbleState>();
        if state.generation.load(Ordering::SeqCst) != generation {
            return;
        }
        let captured = match selection::accessibility_selection() {
            AxSelection::Text(text) if text.chars().count() <= MAX_SELECTION_CHARS => Captured::Known(text),
            AxSelection::Text(_) | AxSelection::Empty => return,
            // Shift+arrows also moves through files, cells and lists, so without
            // readable text there is no sign that any text was selected.
            AxSelection::Unsupported if selected_with == SelectedWith::Keyboard => return,
            AxSelection::Unsupported => Captured::NeedsCopy,
        };
        let anchor = match selected_with {
            SelectedWith::Mouse => Anchor::Mouse,
            SelectedWith::Keyboard => selection::selection_end().map_or(Anchor::Mouse, Anchor::FromTopLeft),
        };
        if state.generation.load(Ordering::SeqCst) != generation {
            return;
        }
        *state.offer.lock().unwrap() = Some(Offer { captured, anchor });
        show(&app, anchor);

        thread::sleep(AUTO_HIDE_AFTER);
        if state.generation.load(Ordering::SeqCst) == generation {
            hide(&app);
        }
    });
}

fn show(app: &AppHandle, anchor: Anchor) {
    let Some(window) = app.get_webview_window(BUBBLE_WINDOW) else {
        return;
    };
    let gap = match anchor {
        Anchor::Mouse => CURSOR_GAP,
        Anchor::FromTopLeft(_) => TEXT_GAP,
    };
    panel::present_near(app, &window, anchor, gap);
}

fn hide(app: &AppHandle) {
    let state = app.state::<BubbleState>();
    state.generation.fetch_add(1, Ordering::SeqCst);
    *state.offer.lock().unwrap() = None;
    if let Some(window) = app.get_webview_window(BUBBLE_WINDOW)
        && window.is_visible().unwrap_or(false)
    {
        let _ = window.hide();
    }
}

#[tauri::command]
pub fn bubble_activate(app: AppHandle) {
    activate(&app);
}

fn activate(app: &AppHandle) {
    let offer = app.state::<BubbleState>().offer.lock().unwrap().take();
    hide(app);
    let Some(Offer { captured, anchor }) = offer else {
        return;
    };
    let app = app.clone();
    thread::spawn(move || {
        let pending = match captured {
            Captured::Known(text) => PendingTranslation::of(Some(text)),
            Captured::NeedsCopy if !permissions::accessibility_granted() => PendingTranslation::needs_permission(),
            Captured::NeedsCopy => {
                floating::hand_focus_back(&app);
                wait_until_devkit_inactive();
                PendingTranslation::of(selection::selected_text_via_copy(&app))
            }
        };
        translate::open_translator(&app, pending, anchor);
    });
}

fn wait_until_devkit_inactive() {
    let deadline = Instant::now() + REFOCUS_TIMEOUT;
    while NSRunningApplication::currentApplication().isActive() && Instant::now() < deadline {
        thread::sleep(REFOCUS_POLL);
    }
    thread::sleep(REFOCUS_SETTLE);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_lone_shift_counts_as_a_tap() {
        assert_eq!(ShiftTap::classify(NSEventModifierFlags::Shift), ShiftTap::Pressed);
        assert_eq!(ShiftTap::classify(NSEventModifierFlags::Shift | NSEventModifierFlags::CapsLock), ShiftTap::Pressed);
        assert_eq!(ShiftTap::classify(NSEventModifierFlags::empty()), ShiftTap::Released);
        assert_eq!(ShiftTap::classify(NSEventModifierFlags::Shift | NSEventModifierFlags::Command), ShiftTap::Other);
    }

    #[test]
    fn recognises_keyboard_selection() {
        let shift = NSEventModifierFlags::Shift;
        let command = NSEventModifierFlags::Command;
        let option = NSEventModifierFlags::Option;
        // Real arrow key events also carry these two flags.
        let arrow = NSEventModifierFlags::Function | NSEventModifierFlags::NumericPad;

        assert!(selects_text(RIGHT_KEY, None, shift | arrow));
        assert!(selects_text(LEFT_KEY, None, shift | option | arrow));
        assert!(selects_text(DOWN_KEY, None, shift | command | arrow));
        assert!(selects_text(0, Some("a"), command));

        assert!(!selects_text(RIGHT_KEY, None, arrow));
        assert!(!selects_text(0, Some("A"), shift));
        assert!(!selects_text(8, Some("c"), command));
        assert!(!selects_text(0, Some("a"), NSEventModifierFlags::Control));
    }
}
