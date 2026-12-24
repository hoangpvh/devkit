use std::cell::RefCell;
use std::ptr::NonNull;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_app_kit::{NSEvent, NSEventMask, NSEventModifierFlags, NSEventType};
use tauri::AppHandle;

use crate::platform::{HeldModifiers, InputEvent, Point};

const HOME_KEY: u16 = 115;
const PAGE_UP_KEY: u16 = 116;
const END_KEY: u16 = 119;
const PAGE_DOWN_KEY: u16 = 121;
const LEFT_KEY: u16 = 123;
const RIGHT_KEY: u16 = 124;
const DOWN_KEY: u16 = 125;
const UP_KEY: u16 = 126;

type Handler = fn(&AppHandle, InputEvent);

thread_local! {
    static MONITOR: RefCell<Option<Retained<AnyObject>>> = const { RefCell::new(None) };
}

pub fn set_watching(app: &AppHandle, wanted: bool, on_event: Handler) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        MONITOR.with_borrow_mut(|monitor| match (wanted, monitor.is_some()) {
            (true, false) => *monitor = install_monitor(handle, on_event),
            (false, true) => remove_monitor(monitor.take()),
            _ => {}
        });
    });
}

fn install_monitor(app: AppHandle, on_event: Handler) -> Option<Retained<AnyObject>> {
    let handler = RcBlock::new(move |event: NonNull<NSEvent>| {
        let event = unsafe { event.as_ref() };
        on_event(&app, describe(&app, event));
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

fn describe(app: &AppHandle, event: &NSEvent) -> InputEvent {
    let cursor = || app.cursor_position().ok().map(|position| Point { x: position.x, y: position.y });
    match event.r#type() {
        NSEventType::FlagsChanged => InputEvent::ModifiersChanged(classify(event.modifierFlags())),
        NSEventType::LeftMouseDown => cursor().map_or(InputEvent::Other, |at| InputEvent::MouseDown { at }),
        NSEventType::LeftMouseUp => {
            let multi_click = event.clickCount() >= 2;
            cursor().map_or(InputEvent::Other, |at| InputEvent::MouseUp { at, multi_click })
        }
        NSEventType::KeyDown => {
            let characters = event.charactersIgnoringModifiers().map(|characters| characters.to_string());
            let selects_text = selects_text(event.keyCode(), characters.as_deref(), event.modifierFlags());
            InputEvent::KeyDown { selects_text }
        }
        _ => InputEvent::Other,
    }
}

fn held_modifiers(flags: NSEventModifierFlags) -> NSEventModifierFlags {
    flags
        & (NSEventModifierFlags::Shift
            | NSEventModifierFlags::Control
            | NSEventModifierFlags::Option
            | NSEventModifierFlags::Command)
}

fn classify(flags: NSEventModifierFlags) -> HeldModifiers {
    let held = held_modifiers(flags);
    if held == NSEventModifierFlags::Shift {
        HeldModifiers::OnlyShift
    } else if held.is_empty() {
        HeldModifiers::None
    } else {
        HeldModifiers::Other
    }
}

fn selects_text(key_code: u16, characters: Option<&str>, flags: NSEventModifierFlags) -> bool {
    let held = held_modifiers(flags);
    let moves_cursor =
        matches!(key_code, HOME_KEY | PAGE_UP_KEY | END_KEY | PAGE_DOWN_KEY | LEFT_KEY | RIGHT_KEY | DOWN_KEY | UP_KEY);
    let selects_all = held == NSEventModifierFlags::Command
        && characters.is_some_and(|characters| characters.eq_ignore_ascii_case("a"));
    selects_all || (moves_cursor && held.contains(NSEventModifierFlags::Shift))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_lone_shift_counts_as_a_tap() {
        assert_eq!(classify(NSEventModifierFlags::Shift), HeldModifiers::OnlyShift);
        assert_eq!(classify(NSEventModifierFlags::Shift | NSEventModifierFlags::CapsLock), HeldModifiers::OnlyShift);
        assert_eq!(classify(NSEventModifierFlags::empty()), HeldModifiers::None);
        assert_eq!(classify(NSEventModifierFlags::Shift | NSEventModifierFlags::Command), HeldModifiers::Other);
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
