use tauri::Wry;
use tauri::image::Image;
use tauri::tray::{TrayIcon, TrayIconBuilder};

const TITLE_SEPARATOR: &str = "   ";
const TRAY_PNG: &[u8] = include_bytes!("../../../icons/tray.png");

pub fn with_icon(builder: TrayIconBuilder<Wry>) -> tauri::Result<TrayIconBuilder<Wry>> {
    Ok(builder.icon_templated(Image::from_bytes(TRAY_PNG)?))
}

pub fn show_status(tray: &TrayIcon, parts: &[&str]) {
    // The icon gives way to the stats, but comes back when there is no text so
    // the menu bar item never shrinks to an invisible, unclickable sliver.
    let combined = (!parts.is_empty()).then(|| parts.join(TITLE_SEPARATOR));
    let icon = combined.is_none().then(|| Image::from_bytes(TRAY_PNG).ok()).flatten();
    let _ = tray.set_icon_templated(icon);
    let _ = tray.set_title(combined);
}
