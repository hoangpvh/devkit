mod about;
mod bubble;
mod clock;
mod error;
mod floating;
mod modules;
mod permissions;
mod platform;
mod popover;
mod preferences;
mod shortcuts;
mod tray;
mod updates;

use tauri::{AppHandle, WebviewWindowBuilder};

#[tauri::command]
fn quit_app(app: AppHandle) {
    app.exit(0);
}

/// On Windows the page in one window already calls commands while the next window is being created,
/// so Tauri must not create them before the state those commands need is in place.
fn create_windows(app: &AppHandle) -> tauri::Result<()> {
    for config in &app.config().app.windows {
        WebviewWindowBuilder::from_config(app, config)?.build()?;
    }
    Ok(())
}

pub fn run() {
    platform::configure(tauri::Builder::default())
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .plugin(tauri_plugin_positioner::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(shortcuts::plugin())
        .manage(popover::PopoverState::default())
        .manage(updates::UpdatesState::default())
        .manage(modules::translate::TranslateState::default())
        .manage(modules::speech::SpeechState::default())
        .manage(modules::keylock::KeylockState::default())
        .manage(modules::awake::AwakeState::default())
        .invoke_handler(tauri::generate_handler![
            quit_app,
            floating::floating_dismiss,
            bubble::bubble_activate,
            preferences::preferences_get,
            preferences::preferences_update,
            permissions::accessibility_status,
            permissions::accessibility_request,
            permissions::accessibility_open_settings,
            about::about_has_project_pages,
            about::about_open_page,
            about::about_open_licenses,
            updates::uninstall,
            updates::installed_temporarily,
            updates::updates_supported,
            updates::updates_found,
            updates::updates_check,
            updates::updates_install,
            shortcuts::shortcuts_list,
            shortcuts::shortcuts_set,
            shortcuts::shortcuts_reset,
            shortcuts::shortcuts_suspend,
            modules::ports::list_ports,
            modules::ports::kill_process,
            modules::clipboard::clipboard_history,
            modules::clipboard::clipboard_copy,
            modules::clipboard::clipboard_paste,
            modules::clipboard::clipboard_toggle_pin,
            modules::clipboard::clipboard_delete,
            modules::clipboard::clipboard_clear,
            modules::clipboard::clipboard_erase_all,
            modules::clipboard::clipboard_settings,
            modules::clipboard::clipboard_running_apps,
            modules::clipboard::clipboard_set_ignored,
            modules::system::system_snapshot,
            modules::system::system_tray_metrics,
            modules::system::system_set_tray_metrics,
            modules::keylock::keylock_lock,
            modules::keylock::keylock_unlock,
            modules::keylock::keylock_status,
            modules::awake::awake_start,
            modules::awake::awake_stop,
            modules::awake::awake_status,
            modules::speech::speech_speak,
            modules::speech::speech_stop,
            modules::translate::translate,
            modules::translate::translate_take_pending,
            modules::translate::translate_email,
            modules::translate::translate_set_email,
        ])
        .setup(|app| {
            let handle = app.handle().clone();
            preferences::start(&handle);
            tray::create(&handle)?;
            modules::clipboard::start(&handle);
            modules::system::start(&handle);
            shortcuts::start(&handle);
            bubble::start(&handle);
            permissions::start(&handle);
            updates::start(&handle);
            create_windows(&handle)?;
            platform::prepare(app);
            if !preferences::current(&handle).onboarded {
                popover::open(&handle);
            }
            Ok(())
        })
        .on_window_event(popover::handle_window_event)
        .build(tauri::generate_context!())
        .expect("error while building DevKit")
        .run(|app, event| match event {
            #[cfg(target_os = "macos")]
            tauri::RunEvent::Reopen { .. } => popover::open(app),
            tauri::RunEvent::Exit => modules::speech::silence(app),
            _ => {}
        });
}
