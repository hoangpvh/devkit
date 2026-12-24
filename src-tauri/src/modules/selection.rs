use std::ffi::c_void;
use std::ptr;
use std::thread;
use std::time::{Duration, Instant};

use objc2::rc::Retained;
use objc2_foundation::{NSPoint, NSRect, NSString};
use tauri::AppHandle;

use super::{clipboard, paste, pasteboard};

type CFTypeRef = *const c_void;

const AX_SUCCESS: i32 = 0;
const AX_TIMEOUT_SECONDS: f32 = 0.5;
const AX_VALUE_CGRECT: u32 = 3;
// Native text views describe a selection as a character range, web content as
// a text marker range.
const BOUNDS_QUERIES: [(&str, &str); 2] = [
    ("AXSelectedTextRange", "AXBoundsForRange"),
    ("AXSelectedTextMarkerRange", "AXBoundsForTextMarkerRange"),
];
const COPY_WAIT: Duration = Duration::from_millis(800);
const COPY_POLL: Duration = Duration::from_millis(15);
// Covers the synthetic ⌘C plus the restore of the user's clipboard, so neither
// shows up in clipboard history.
const SUPPRESS_HISTORY_FOR: Duration = Duration::from_millis(1500);

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn AXUIElementCreateSystemWide() -> CFTypeRef;
    fn AXUIElementCopyAttributeValue(element: CFTypeRef, attribute: CFTypeRef, value: *mut CFTypeRef) -> i32;
    fn AXUIElementSetMessagingTimeout(element: CFTypeRef, seconds: f32) -> i32;
    fn AXUIElementCopyParameterizedAttributeValue(
        element: CFTypeRef,
        attribute: CFTypeRef,
        parameter: CFTypeRef,
        value: *mut CFTypeRef,
    ) -> i32;
    fn AXValueGetTypeID() -> usize;
    fn AXValueGetValue(value: CFTypeRef, value_type: u32, output: *mut c_void) -> u8;
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFRelease(object: CFTypeRef);
    fn CFGetTypeID(object: CFTypeRef) -> usize;
    fn CFStringGetTypeID() -> usize;
}

pub enum Selection {
    Text(String),
    Nothing,
    NeedsPermission,
}

pub enum AxSelection {
    Text(String),
    Empty,
    Unsupported,
}

pub fn has_permission() -> bool {
    paste::can_paste()
}

pub fn read_selected_text(app: &AppHandle) -> Selection {
    if !has_permission() {
        return Selection::NeedsPermission;
    }
    let text = match accessibility_selection() {
        AxSelection::Text(text) => Some(text),
        AxSelection::Empty | AxSelection::Unsupported => selected_text_via_copy(app),
    };
    text.filter(|text| !text.trim().is_empty())
        .map_or(Selection::Nothing, Selection::Text)
}

fn copy_attribute(element: CFTypeRef, name: &str) -> Option<CFTypeRef> {
    let attribute = NSString::from_str(name);
    let mut value: CFTypeRef = ptr::null();
    let status = unsafe { AXUIElementCopyAttributeValue(element, Retained::as_ptr(&attribute).cast(), &mut value) };
    (status == AX_SUCCESS && !value.is_null()).then_some(value)
}

fn focused_element() -> Option<CFTypeRef> {
    unsafe {
        let system = AXUIElementCreateSystemWide();
        AXUIElementSetMessagingTimeout(system, AX_TIMEOUT_SECONDS);
        let focused = copy_attribute(system, "AXFocusedUIElement");
        CFRelease(system);
        focused
    }
}

fn copy_bounds(element: CFTypeRef, range_name: &str, bounds_name: &str) -> Option<NSRect> {
    let range = copy_attribute(element, range_name)?;
    let attribute = NSString::from_str(bounds_name);
    let mut value: CFTypeRef = ptr::null();
    unsafe {
        let status = AXUIElementCopyParameterizedAttributeValue(
            element,
            Retained::as_ptr(&attribute).cast(),
            range,
            &mut value,
        );
        CFRelease(range);
        if status != AX_SUCCESS || value.is_null() {
            return None;
        }
        let mut bounds = NSRect::ZERO;
        let is_rect = CFGetTypeID(value) == AXValueGetTypeID()
            && AXValueGetValue(value, AX_VALUE_CGRECT, (&raw mut bounds).cast()) != 0;
        CFRelease(value);
        (is_rect && bounds.size.width > 0.0 && bounds.size.height > 0.0).then_some(bounds)
    }
}

/// Bottom-right corner of the selected text, measured from the top-left of the primary screen.
pub fn selection_end() -> Option<NSPoint> {
    let focused = focused_element()?;
    let bounds = BOUNDS_QUERIES
        .iter()
        .find_map(|(range_name, bounds_name)| copy_bounds(focused, range_name, bounds_name));
    unsafe { CFRelease(focused) };
    bounds.map(|bounds| {
        NSPoint::new(bounds.origin.x + bounds.size.width, bounds.origin.y + bounds.size.height)
    })
}

pub fn accessibility_selection() -> AxSelection {
    unsafe {
        let Some(focused) = focused_element() else {
            return AxSelection::Unsupported;
        };
        let value = copy_attribute(focused, "AXSelectedText");
        CFRelease(focused);
        let Some(value) = value else {
            return AxSelection::Unsupported;
        };
        if CFGetTypeID(value) != CFStringGetTypeID() {
            CFRelease(value);
            return AxSelection::Unsupported;
        }
        match Retained::from_raw(value as *mut NSString) {
            Some(text) if !text.to_string().trim().is_empty() => AxSelection::Text(text.to_string()),
            _ => AxSelection::Empty,
        }
    }
}

pub fn selected_text_via_copy(app: &AppHandle) -> Option<String> {
    clipboard::suppress_recording(app, SUPPRESS_HISTORY_FOR);
    let saved = pasteboard::read();
    let before = pasteboard::change_count();
    paste::send_copy();

    let deadline = Instant::now() + COPY_WAIT;
    while pasteboard::change_count() == before && Instant::now() < deadline {
        thread::sleep(COPY_POLL);
    }
    if pasteboard::change_count() == before {
        return None;
    }
    let copied = pasteboard::read_text();
    if let Some(saved) = saved {
        pasteboard::write(&saved, false);
    }
    copied
}
