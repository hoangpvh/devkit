# What DevKit stores and sends

DevKit has no account, no analytics and no crash reporting. It contacts two outside services, both described below.

## Stored on your computer

Everything is in `~/Library/Application Support/com.phamhoang.devkit` on macOS and in `%APPDATA%\com.phamhoang.devkit` on Windows. Other user accounts cannot read these files. DevKit does not encrypt them, so turn on FileVault or BitLocker if someone else could get hold of your computer.

| What | Limits |
|---|---|
| Copied text and its formatting, with the name of the app it came from and the time | The last 200 items plus the ones you pinned. Text over 50,000 characters is skipped |
| Copied images | 20 MB each and 300 MB in total. The oldest unpinned images go first |
| Settings and shortcuts | |
| Your email address, if you add one for a higher translation limit | |

DevKit never saves items that password managers mark as secret or temporary. It also ignores copies made in 1Password, Bitwarden, KeePassXC and Proton Pass, in Keychain Access and Passwords on macOS, in Dashlane and KeePass on Windows, and in any app you add. Turning the Clipboard module off stops the recording.

**To delete it:** Settings → Erase clipboard history removes every item, including pinned ones and images.

### Removing everything

Settings → Uninstall DevKit removes the app, all of the above, its caches and its login item.

On Windows you can also uninstall DevKit in Windows Settings → Apps. Tick "Delete the application data" there, or your clipboard history stays in these two folders:

```
%APPDATA%\com.phamhoang.devkit
%LOCALAPPDATA%\com.phamhoang.devkit
```

On a Mac, if you already deleted the app, remove these yourself. Any of them may be missing:

```
~/Library/Application Support/com.phamhoang.devkit
~/Library/Caches/com.phamhoang.devkit
~/Library/HTTPStorages/com.phamhoang.devkit
~/Library/LaunchAgents/DevKit.plist
~/Library/Preferences/com.phamhoang.devkit.plist
~/Library/Saved Application State/com.phamhoang.devkit.savedState
~/Library/WebKit/com.phamhoang.devkit
```

macOS keeps DevKit in System Settings → Privacy & Security → Accessibility until you remove it there with the minus button.

## Sent to MyMemory when you translate

Nothing is sent until you agree. After that, each translation sends:

- the text you translate, up to 5,000 characters
- the language you translate into
- your email address, if you added one

MyMemory also sees your IP address, as any website does. It is run by Translated. [Its terms](https://mymemory.translated.net/terms-and-conditions) say that it keeps submitted text long term and may share it with partners. **Don't translate passwords, customer data or anything confidential.**

You can withdraw your agreement in Settings, which stops all translation. DevKit cannot delete text that MyMemory already has.

Reading text aloud uses the voices on your computer and sends nothing.

## Sent when checking for updates

Once a day DevKit downloads a small file with the latest version number from the site that hosts its downloads. The request contains nothing about you or your computer beyond your IP address. You can turn this off in Settings. DevKit asks before it installs an update, and refuses any package that is not signed with its update key.

## Selected text and key presses

With the translation icon turned on, and on macOS the Accessibility permission, DevKit watches for the mouse and key events that end a selection. When you select text, it reads that text to decide whether to show the icon, and keeps it in memory only while the icon is showing. It does not save it or send it unless you ask for a translation.

Some apps don't let others read their selection. If you click the icon there, DevKit copies the selection, then puts back what was on your clipboard.

DevKit does not record what you type. To stop watching for selections, turn off "Icon next to selected text" in Settings.
