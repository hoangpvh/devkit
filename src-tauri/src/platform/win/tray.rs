use tauri::Wry;
use tauri::image::Image;
use tauri::tray::{TrayIcon, TrayIconBuilder};

const TRAY_PNG: &[u8] = include_bytes!("../../../icons/32x32.png");
const TOOLTIP: &str = "DevKit";

pub fn with_icon(builder: TrayIconBuilder<Wry>) -> tauri::Result<TrayIconBuilder<Wry>> {
    Ok(builder.icon(Image::from_bytes(TRAY_PNG)?))
}

/// The notification area has no room for text, so it shows on hover instead.
pub fn show_status(tray: &TrayIcon, parts: &[&str]) {
    let lines: Vec<&str> = [TOOLTIP].into_iter().chain(parts.iter().copied()).collect();
    let _ = tray.set_tooltip(Some(lines.join("\n")));
}
