use objc2::runtime::{AnyClass, AnyObject};
use objc2::{define_class, ClassType, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSApplication, NSEvent, NSPanel, NSScreen, NSWindow, NSWindowCollectionBehavior, NSWindowStyleMask,
};
use objc2_foundation::{NSPoint, NSRect, NSSize};
use tauri::{AppHandle, Manager, WebviewWindow};

use crate::bubble::BUBBLE_WINDOW;

define_class!(
    #[unsafe(super(NSPanel, NSWindow))]
    #[thread_kind = MainThreadOnly]
    #[name = "DevKitPanel"]
    struct KeyPanel;

    impl KeyPanel {
        #[unsafe(method(canBecomeKeyWindow))]
        fn can_become_key_window(&self) -> bool {
            true
        }

        #[unsafe(method(canBecomeMainWindow))]
        fn can_become_main_window(&self) -> bool {
            false
        }
    }
);

define_class!(
    #[unsafe(super(NSPanel, NSWindow))]
    #[thread_kind = MainThreadOnly]
    #[name = "DevKitPassivePanel"]
    struct PassivePanel;

    impl PassivePanel {
        #[unsafe(method(canBecomeKeyWindow))]
        fn can_become_key_window(&self) -> bool {
            false
        }

        #[unsafe(method(canBecomeMainWindow))]
        fn can_become_main_window(&self) -> bool {
            false
        }
    }
);

// macOS only shows another app's window over a full-screen app when it is a
// non-activating panel; a regular window makes DevKit active and stays on the
// desktop Space. Tauri has no panel windows, so each window's class is swapped
// for an NSPanel subclass, which is safe because NSPanel adds no instance
// storage over NSWindow.
pub fn convert_windows(app: &AppHandle) {
    if NSPanel::class().instance_size() != NSWindow::class().instance_size() {
        return;
    }
    for (label, window) in app.webview_windows() {
        let class = if label == BUBBLE_WINDOW { PassivePanel::class() } else { KeyPanel::class() };
        convert(&window, class);
    }
}

fn convert(window: &WebviewWindow, class: &AnyClass) {
    let Ok(handle) = window.ns_window() else {
        return;
    };
    unsafe { objc2::ffi::object_setClass(handle.cast::<AnyObject>(), class) };
    let panel = unsafe { &*handle.cast::<NSPanel>() };
    panel.setStyleMask(panel.styleMask() | NSWindowStyleMask::NonactivatingPanel);
    panel.setFloatingPanel(true);
    panel.setHidesOnDeactivate(false);
    panel.setCollectionBehavior(
        panel.collectionBehavior()
            | NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::FullScreenAuxiliary,
    );
}

const SCREEN_MARGIN: f64 = 8.0;

#[derive(Clone, Copy)]
pub enum Anchor {
    Mouse,
    FromTopLeft(NSPoint),
}

impl Anchor {
    fn resolve(self, main_thread: MainThreadMarker) -> NSPoint {
        match self {
            Self::Mouse => NSEvent::mouseLocation(),
            Self::FromTopLeft(point) => {
                let primary_height = NSScreen::screens(main_thread)
                    .firstObject()
                    .map_or(0.0, |screen| screen.frame().size.height);
                flip_vertically(point, primary_height)
            }
        }
    }
}

// Accessibility measures down from the top of the primary screen, AppKit up from its bottom.
fn flip_vertically(point: NSPoint, primary_height: f64) -> NSPoint {
    NSPoint::new(point.x, primary_height - point.y)
}

pub fn present(app: &AppHandle, window: &WebviewWindow) {
    unhide_without_activation(app);
    let _ = window.show();
}

pub fn present_near(app: &AppHandle, window: &WebviewWindow, anchor: Anchor, gap: NSSize) {
    let Ok(handle) = window.ns_window() else {
        return;
    };
    let handle = handle as usize;
    let app_handle = app.clone();
    let window = window.clone();
    let _ = app.run_on_main_thread(move || {
        let Some(main_thread) = MainThreadMarker::new() else {
            return;
        };
        let ns_window = unsafe { &*(handle as *const NSWindow) };
        let point = anchor.resolve(main_thread);
        if let Some(area) = visible_area_containing(point, main_thread) {
            ns_window.setFrameOrigin(origin_near(point, ns_window.frame().size, area, gap));
        }
        present(&app_handle, &window);
    });
}

fn visible_area_containing(point: NSPoint, main_thread: MainThreadMarker) -> Option<NSRect> {
    NSScreen::screens(main_thread)
        .iter()
        .find(|screen| contains(screen.frame(), point))
        .or_else(|| NSScreen::mainScreen(main_thread))
        .map(|screen| screen.visibleFrame())
}

fn contains(rect: NSRect, point: NSPoint) -> bool {
    point.x >= rect.origin.x
        && point.x <= rect.origin.x + rect.size.width
        && point.y >= rect.origin.y
        && point.y <= rect.origin.y + rect.size.height
}

// AppKit coordinates grow upwards, so "below the point" means a smaller y.
fn origin_near(point: NSPoint, size: NSSize, area: NSRect, gap: NSSize) -> NSPoint {
    let below = point.y - gap.height - size.height;
    let above = point.y + gap.height;
    let fits_below = below >= area.origin.y + SCREEN_MARGIN;
    let y = if fits_below { below } else { above };
    let x = point.x + gap.width;

    let clamp = |value: f64, start: f64, length: f64, extent: f64| {
        let min = start + SCREEN_MARGIN;
        let max = start + length - extent - SCREEN_MARGIN;
        if max < min { min } else { value.clamp(min, max) }
    };
    NSPoint::new(
        clamp(x, area.origin.x, area.size.width, size.width),
        clamp(y, area.origin.y, area.size.height, size.height),
    )
}

pub fn unhide_without_activation(app: &AppHandle) {
    let unhide = || {
        if let Some(main_thread) = MainThreadMarker::new() {
            NSApplication::sharedApplication(main_thread).unhideWithoutActivation();
        }
    };
    if MainThreadMarker::new().is_some() {
        unhide();
    } else {
        let _ = app.run_on_main_thread(unhide);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: NSRect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1440.0, 870.0));
    const PANEL: NSSize = NSSize::new(420.0, 220.0);
    const GAP: NSSize = NSSize::new(0.0, 12.0);

    fn place(x: f64, y: f64) -> (f64, f64) {
        let origin = origin_near(NSPoint::new(x, y), PANEL, AREA, GAP);
        (origin.x, origin.y)
    }

    #[test]
    fn opens_below_and_right_of_the_cursor_when_there_is_room() {
        assert_eq!(place(300.0, 600.0), (300.0, 600.0 - 12.0 - 220.0));
    }

    #[test]
    fn flips_above_the_cursor_near_the_bottom_edge() {
        assert_eq!(place(300.0, 100.0), (300.0, 112.0));
    }

    #[test]
    fn stays_inside_the_right_and_top_edges() {
        assert_eq!(place(1430.0, 865.0), (1440.0 - 420.0 - SCREEN_MARGIN, 865.0 - 12.0 - 220.0));
        let tall = origin_near(NSPoint::new(10.0, 200.0), NSSize::new(420.0, 800.0), AREA, GAP);
        assert_eq!(tall.y, 870.0 - 800.0 - SCREEN_MARGIN);
    }

    #[test]
    fn converts_accessibility_points_to_appkit() {
        let flipped = flip_vertically(NSPoint::new(100.0, 30.0), 900.0);
        assert_eq!((flipped.x, flipped.y), (100.0, 870.0));
    }

    #[test]
    fn selections_reaching_past_the_screen_still_anchor_inside_it() {
        assert_eq!(place(600.0, -3000.0), (600.0, SCREEN_MARGIN));
    }
}
