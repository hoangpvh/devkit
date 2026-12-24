use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use std::sync::Mutex;

use tauri::{AppHandle, Manager};

use crate::popover;

pub const TRAY_ID: &str = "devkit";
const OPEN_ITEM: &str = "open";
const QUIT_ITEM: &str = "quit";
const TITLE_SEPARATOR: &str = "   ";
const TRAY_PNG: &[u8] = include_bytes!("../icons/tray.png");

#[derive(Clone, Copy)]
pub enum TitleSlot {
    KeepAwake,
    System,
}

#[derive(Default)]
struct TrayTitle {
    keep_awake: Option<String>,
    system: Option<String>,
}

pub fn set_title_part(app: &AppHandle, slot: TitleSlot, text: Option<String>) {
    let state = app.state::<Mutex<TrayTitle>>();
    let mut title = state.lock().unwrap();
    let part = match slot {
        TitleSlot::KeepAwake => &mut title.keep_awake,
        TitleSlot::System => &mut title.system,
    };
    if *part == text {
        return;
    }
    *part = text;
    // The icon gives way to the stats, but comes back when there is no text so
    // the menu bar item never shrinks to an invisible, unclickable sliver.
    let parts: Vec<&str> = [&title.keep_awake, &title.system].into_iter().flatten().map(String::as_str).collect();
    let combined = (!parts.is_empty()).then(|| parts.join(TITLE_SEPARATOR));
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let icon = combined.is_none().then(|| Image::from_bytes(TRAY_PNG).ok()).flatten();
        let _ = tray.set_icon_templated(icon);
        let _ = tray.set_title(combined);
    }
}


pub fn create(app: &AppHandle) -> tauri::Result<()> {
    app.manage(Mutex::new(TrayTitle::default()));
    let open = MenuItem::with_id(app, OPEN_ITEM, "Mở DevKit", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, QUIT_ITEM, "Thoát DevKit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &PredefinedMenuItem::separator(app)?, &quit])?;

    TrayIconBuilder::with_id(TRAY_ID)
        .icon_templated(Image::from_bytes(TRAY_PNG)?)
        .tooltip("DevKit")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            OPEN_ITEM => popover::open(app),
            QUIT_ITEM => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            let app = tray.app_handle();
            tauri_plugin_positioner::on_tray_event(app, &event);
            popover::mark_tray_located(app);
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                popover::toggle(app);
            }
        })
        .build(app)?;
    Ok(())
}
