use std::thread;
use std::time::Duration;

use tauri::{AppHandle, Monitor, PhysicalPosition, WebviewWindow, Window};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    HWND_TOPMOST, SW_HIDE, SWP_NOACTIVATE, SWP_NOSIZE, SWP_SHOWWINDOW, SetWindowPos, ShowWindow,
};

use super::focus;
use super::placement::{Area, corner_nearest, origin_near};
use crate::platform::{Anchor, Point, Size};
use crate::tray::TRAY_ID;

// Dragging a window or opening its dropdown blurs the web view for an instant
// while the window itself stays in front.
const BLUR_SETTLE: Duration = Duration::from_millis(80);

pub fn present(_app: &AppHandle, window: &WebviewWindow) {
    focus::remember();
    let _ = window.show();
    let _ = window.set_focus();
}

pub fn present_popover(app: &AppHandle, window: &WebviewWindow, _tray_located: bool) {
    move_next_to_tray(app, window);
    present(app, window);
}

pub fn present_near(app: &AppHandle, window: &WebviewWindow, anchor: Anchor, gap: Size) {
    if let Some(origin) = origin_beside(app, window, anchor, gap) {
        move_to(window, origin);
    }
    present(app, window);
}

/// Tauri's own `show` activates the window, which would take focus away from the selected text.
/// Showing it in any other way leaves it behind an app that is itself always on top, unless it is raised as well.
pub fn present_passively_near(app: &AppHandle, window: &WebviewWindow, anchor: Anchor, gap: Size) {
    focus::remember();
    if let (Some(origin), Ok(handle)) = (origin_beside(app, window, anchor, gap), window.hwnd()) {
        let show = SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW;
        let _ = unsafe { SetWindowPos(handle, Some(HWND_TOPMOST), origin.x as i32, origin.y as i32, 0, 0, show) };
    }
}

pub fn hide_passively(window: &WebviewWindow) {
    if let Ok(handle) = window.hwnd() {
        let _ = unsafe { ShowWindow(handle, SW_HIDE) };
    }
}

/// Runs `hide` if the window that lost focus has really been left.
pub fn after_leaving(window: &Window, hide: impl FnOnce() + Send + 'static) {
    let Ok(HWND(handle)) = window.hwnd() else {
        return;
    };
    let handle = handle as isize;
    thread::spawn(move || {
        thread::sleep(BLUR_SETTLE);
        if !focus::is_in_front(HWND(handle as _)) {
            hide();
        }
    });
}

fn origin_beside(app: &AppHandle, window: &WebviewWindow, anchor: Anchor, gap: Size) -> Option<Point> {
    let point = match anchor {
        Anchor::Text(point) => point,
        Anchor::Mouse => app.cursor_position().map(|cursor| Point { x: cursor.x, y: cursor.y }).ok()?,
    };
    let monitor =
        app.monitor_from_point(point.x, point.y).ok().flatten().or_else(|| app.primary_monitor().ok().flatten())?;
    let (panel, area) = sizes_on(&monitor, window)?;
    Some(origin_near(point, panel, area, gap, monitor.scale_factor()))
}

fn move_next_to_tray(app: &AppHandle, window: &WebviewWindow) {
    let icon = app.tray_by_id(TRAY_ID).and_then(|tray| tray.rect().ok().flatten()).map(|rect| {
        let (position, size) = (rect.position.to_physical::<f64>(1.0), rect.size.to_physical::<f64>(1.0));
        Point { x: position.x + size.width / 2.0, y: position.y + size.height / 2.0 }
    });
    let monitor = icon
        .and_then(|icon| app.monitor_from_point(icon.x, icon.y).ok().flatten())
        .or_else(|| app.primary_monitor().ok().flatten());
    if let Some(monitor) = monitor
        && let Some((panel, area)) = sizes_on(&monitor, window)
    {
        let taskbar_corner = Point { x: area.origin.x + area.size.width, y: area.origin.y + area.size.height };
        move_to(window, corner_nearest(icon.unwrap_or(taskbar_corner), panel, area, monitor.scale_factor()));
    }
}

fn move_to(window: &WebviewWindow, origin: Point) {
    let _ = window.set_position(PhysicalPosition::new(origin.x, origin.y));
}

/// A window changes size when it moves to a screen with another scale, so its size there is worked out first.
fn sizes_on(monitor: &Monitor, window: &WebviewWindow) -> Option<(Size, Area)> {
    let size = window.outer_size().ok()?;
    let resize = monitor.scale_factor() / window.scale_factor().ok()?;
    let panel = Size { width: f64::from(size.width) * resize, height: f64::from(size.height) * resize };
    let work_area = monitor.work_area();
    let area = Area {
        origin: Point { x: f64::from(work_area.position.x), y: f64::from(work_area.position.y) },
        size: Size { width: f64::from(work_area.size.width), height: f64::from(work_area.size.height) },
    };
    Some((panel, area))
}
