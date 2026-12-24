mod modules;
mod bubble;
mod floating;
mod panel;
mod popover;
mod shortcuts;
mod tray;

#[tauri::command]
fn quit_app(app: tauri::AppHandle) {
    app.exit(0);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .plugin(tauri_plugin_positioner::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(shortcuts::plugin())
        .manage(popover::PopoverState::default())
        .manage(modules::translate::TranslateState::default())
        .manage(modules::speech::SpeechState::default())
        .manage(modules::keylock::KeylockState::default())
        .manage(modules::awake::AwakeState::default())
        .invoke_handler(tauri::generate_handler![
            quit_app,
            floating::floating_dismiss,
            bubble::bubble_activate,
            shortcuts::shortcuts_list,
            shortcuts::shortcuts_set,
            shortcuts::shortcuts_reset,
            shortcuts::shortcuts_suspend,
            modules::ports::list_ports,
            modules::ports::kill_process,
            modules::clipboard::clipboard_history,
            modules::clipboard::clipboard_copy,
            modules::clipboard::clipboard_paste,
            modules::clipboard::clipboard_can_paste,
            modules::clipboard::clipboard_request_paste_permission,
            modules::clipboard::clipboard_toggle_pin,
            modules::clipboard::clipboard_delete,
            modules::clipboard::clipboard_clear,
            modules::clipboard::clipboard_set_recording,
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
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            tray::create(app.handle())?;
            panel::convert_windows(app.handle());
            modules::clipboard::start(app.handle());
            modules::system::start(app.handle());
            shortcuts::start(app.handle());
            bubble::start(app.handle());
            Ok(())
        })
        .on_window_event(popover::handle_window_event)
        .build(tauri::generate_context!())
        .expect("error while building DevKit")
        .run(|app, event| {
            if let tauri::RunEvent::Reopen { .. } = event {
                popover::open(app);
            }
        });
}
