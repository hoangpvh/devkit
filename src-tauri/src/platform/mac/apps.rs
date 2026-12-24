use objc2_app_kit::{NSApplicationActivationPolicy, NSRunningApplication, NSWorkspace};

use crate::platform::AppInfo;

pub const PASSWORD_MANAGERS: [(&str, &str); 6] = [
    ("1Password", "com.1password.1password"),
    ("Bitwarden", "com.bitwarden.desktop"),
    ("KeePassXC", "org.keepassxc.keepassxc"),
    ("Keychain Access", "com.apple.keychainaccess"),
    ("Passwords", "com.apple.Passwords"),
    ("Proton Pass", "me.proton.pass.electron"),
];

fn describe(app: &NSRunningApplication) -> Option<AppInfo> {
    let bundle_id = app.bundleIdentifier()?.to_string();
    let name = app.localizedName().map(|name| name.to_string()).unwrap_or_else(|| bundle_id.clone());
    Some(AppInfo { name, bundle_id })
}

pub fn frontmost() -> Option<AppInfo> {
    let app = NSWorkspace::sharedWorkspace().frontmostApplication()?;
    describe(&app)
}

pub fn running_regular_apps() -> Vec<AppInfo> {
    let mut apps: Vec<AppInfo> = NSWorkspace::sharedWorkspace()
        .runningApplications()
        .iter()
        .filter(|app| app.activationPolicy() == NSApplicationActivationPolicy::Regular)
        .filter_map(|app| describe(&app))
        .collect();
    apps.sort();
    apps.dedup();
    apps
}
