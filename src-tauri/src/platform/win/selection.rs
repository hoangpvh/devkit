use std::ffi::c_void;

use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize, SAFEARRAY,
};
use windows::Win32::System::Ole::{SafeArrayDestroy, SafeArrayGetElement, SafeArrayGetUBound};
use windows::Win32::UI::Accessibility::{
    CUIAutomation8, IUIAutomation2, IUIAutomationTextPattern, IUIAutomationTextRange, UIA_TextPatternId,
};

use crate::platform::{Point, SelectedText};

const ACCESSIBILITY_TIMEOUT_MS: u32 = 500;
// The focused element is often a paragraph or link inside the document that owns the selection.
const MAX_ANCESTORS: usize = 12;
// One more than the longest text DevKit translates, so callers can tell it was too long.
const MAX_CHARS_READ: i32 = 5001;
const RECTANGLE_VALUES: usize = 4;

struct ComSession;

impl ComSession {
    fn start() -> Option<Self> {
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok().then_some(Self)
    }
}

impl Drop for ComSession {
    fn drop(&mut self) {
        unsafe { CoUninitialize() };
    }
}

/// Must run on a thread of its own: it waits for the other app to answer.
pub fn selected_text() -> SelectedText {
    let Some(_com) = ComSession::start() else {
        return SelectedText::Unsupported;
    };
    let Some(pattern) = focused_text_pattern() else {
        return SelectedText::Unsupported;
    };
    let text = first_selected_range(&pattern)
        .and_then(|range| unsafe { range.GetText(MAX_CHARS_READ) }.ok())
        .map(|text| text.to_string())
        .filter(|text| !text.trim().is_empty());
    text.map_or(SelectedText::Empty, SelectedText::Text)
}

/// Bottom-right corner of the selected text. Must run on a thread of its own as well.
pub fn selection_end() -> Option<Point> {
    let _com = ComSession::start()?;
    end_of(&first_selected_range(&focused_text_pattern()?)?)
}

fn focused_text_pattern() -> Option<IUIAutomationTextPattern> {
    unsafe {
        let automation: IUIAutomation2 = CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER).ok()?;
        let _ = automation.SetConnectionTimeout(ACCESSIBILITY_TIMEOUT_MS);
        let _ = automation.SetTransactionTimeout(ACCESSIBILITY_TIMEOUT_MS);
        let walker = automation.ControlViewWalker().ok()?;
        let mut element = automation.GetFocusedElement().ok()?;
        for _ in 0..MAX_ANCESTORS {
            if let Ok(pattern) = element.GetCurrentPatternAs(UIA_TextPatternId) {
                return Some(pattern);
            }
            element = walker.GetParentElement(&element).ok()?;
        }
        None
    }
}

fn first_selected_range(pattern: &IUIAutomationTextPattern) -> Option<IUIAutomationTextRange> {
    unsafe {
        let ranges = pattern.GetSelection().ok()?;
        (ranges.Length().ok()? > 0).then(|| ranges.GetElement(0).ok()).flatten()
    }
}

fn end_of(range: &IUIAutomationTextRange) -> Option<Point> {
    let rectangles = take_numbers(unsafe { range.GetBoundingRectangles() }.ok()?);
    let &[left, top, width, height] = rectangles.as_chunks::<RECTANGLE_VALUES>().0.last()?;
    (width > 0.0 && height > 0.0).then_some(Point { x: left + width, y: top + height })
}

fn take_numbers(array: *mut SAFEARRAY) -> Vec<f64> {
    if array.is_null() {
        return Vec::new();
    }
    unsafe {
        let last_index = SafeArrayGetUBound(array, 1).unwrap_or(-1);
        let numbers = (0..=last_index)
            .filter_map(|index| {
                let mut number = 0f64;
                SafeArrayGetElement(array, &index, (&raw mut number).cast::<c_void>()).ok()?;
                Some(number)
            })
            .collect();
        let _ = SafeArrayDestroy(array);
        numbers
    }
}
