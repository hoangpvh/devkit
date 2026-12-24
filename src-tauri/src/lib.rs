mod about;
mod bubble;
mod clock;
mod error;
mod floating;
mod modules;
mod panel;
mod permissions;
mod popover;
mod preferences;
mod shortcuts;
mod tray;
mod uninstall;
mod updates;

#[tauri::command]
fn quit_app(app: tauri::AppHandle) {
    app.exit(0);
}

pub fn run() {
    tauri::Builder::default()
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
            uninstall::uninstall,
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
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            let app = app.handle();
            preferences::start(app);
            tray::create(app)?;
            panel::convert_windows(app);
            modules::clipboard::start(app);
            modules::system::start(app);
            shortcuts::start(app);
            bubble::start(app);
            permissions::start(app);
            updates::start(app);
            if !preferences::current(app).onboarded {
                popover::open(app);
            }
            Ok(())
        })
        .on_window_event(popover::handle_window_event)
        .build(tauri::generate_context!())
        .expect("error while building DevKit")
        .run(|app, event| match event {
            tauri::RunEvent::Reopen { .. } => popover::open(app),
            tauri::RunEvent::Exit => modules::speech::silence(app),
            _ => {}
        });
}
