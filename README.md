# DevKit

[![CI](https://github.com/hoangpvh/devkit/actions/workflows/ci.yml/badge.svg)](https://github.com/hoangpvh/devkit/actions/workflows/ci.yml)

A toolkit for developers that lives in the macOS menu bar or the Windows system tray. See what is holding a port and stop it, find what is slowing the computer down, search what you copied, translate selected text, and lock the keyboard to clean it.

Built with Tauri 2, Rust, React and TypeScript. The interface is in English and Vietnamese.

![Ports, System and Clipboard modules](docs/images/modules.png)

![Clipboard picker, quick translation, keyboard lock and Utilities in dark mode](docs/images/floating.png)

*Screens shown with sample data.*

## What it does

| Module | |
|---|---|
| **Ports** | Lists listening TCP ports with the process, framework and project folder behind each one. Open it in the browser, copy the URL, or stop the process |
| **System** | CPU, memory, disk and network, plus the busiest apps with their helper processes grouped together. CPU and memory can also show in the menu bar, or on the tray icon in Windows |
| **Clipboard** | Keeps the last 200 copies, text with its formatting and images. Search, pin, and paste at the pointer. Skips items password managers mark as secret, and any app you choose |
| **Translate** | Select text in any app, then click the icon that appears or tap Shift. Where no icon appears, use the shortcut. Vietnamese ↔ English automatically, or into Japanese, Korean or Chinese. Reads text aloud with the voices built into the system |
| **Utilities** | Lock the keyboard while you wipe it. Keep the computer awake for a set time |

Every module can be turned off, and a module that is off does nothing in the background.

| Default shortcut | macOS | Windows |
|---|---|---|
| Open or hide DevKit | ⌘ ⇧ Space | Ctrl+Alt+D |
| Clipboard at the pointer | ⌘ ⇧ V | Ctrl+Shift+V |
| Translate the selected text, for apps where no icon appears | ⌃ ⌥ T | Ctrl+Alt+T |

You can change all three in Settings.

## Install

### macOS

You need a Mac with Apple silicon and macOS 13 or later.

1. Download [DevKit.dmg](https://github.com/hoangpvh/devkit/releases/latest/download/DevKit.dmg), open it and drag DevKit into Applications.
2. Open DevKit. macOS says it could not verify the app, because DevKit is not registered with Apple's paid developer programme. Choose **Done**.
3. In System Settings → Privacy & Security, scroll down and choose **Open Anyway**, then enter your password.

You do this once.

### Windows

You need 64-bit Windows 10 or 11.

1. Download [DevKit-Setup.exe](https://github.com/hoangpvh/devkit/releases/latest/download/DevKit-Setup.exe) and open it.
2. Windows says it protected your PC, because DevKit is not signed with a paid certificate. Choose **More info**, then **Run anyway**.
3. DevKit opens next to the clock. If you can't see its icon, click the **^** arrow and drag it onto the taskbar.

It installs for your user account only and does not ask for administrator rights.

On both systems DevKit then checks for new versions daily and asks before installing one.

## The Accessibility permission on macOS

macOS asks for this permission before an app may act on other apps. DevKit uses it to paste a clipboard item into the app you are using, to read the text you select so it can offer a translation, and to block the keyboard while it is locked. Everything else works without it. Windows has no such permission.

## Privacy

DevKit has no account and no analytics. Clipboard history stays on your computer. Text goes to an outside service, [MyMemory](https://mymemory.translated.net), only when you translate, and only after you have agreed. Read [what DevKit stores and sends](PRIVACY.md) before translating anything confidential.

## Uninstall

Settings → Uninstall DevKit removes the app, its settings, clipboard history, caches and login item. [Doing it by hand](PRIVACY.md#removing-everything) takes a minute.

## How it is built

A few decisions that shaped the code:

- **Rules live in the backend.** Consent to translate is checked in Rust before a request leaves, so a bug in the interface can't send text. The same goes for protected processes and turned-off modules.
- **The interface has few rights.** A strict content security policy blocks inline scripts and all outside requests, and each window gets only the system permissions and links it needs.
- **Updates can't be swapped.** Packages are signed, and the signature covers the version number, so an old package can't pass as a new one.
- **Your clipboard comes back whole.** Where an app hides its selection, DevKit copies it and then restores every format that was there before, files included.
- **Saved files are never half written.** Each save goes to a temporary file that replaces the old one in a single step, readable only by you.
- **One set of rules, two systems.** Everything that talks to the operating system sits in `platform/mac` and `platform/win`, behind the same functions. The rules and the interface are shared, so a fix reaches both.
- **The Windows app is used before it ships.** On every push, CI installs it on a clean Windows machine, works through each module with real keys and clicks, updates it and uninstalls it.
- **Every failure has a message.** The backend returns error codes and the interface owns the wording, in both languages. The type checker rejects a missing translation, and a lint rule rejects an ignored failure.

## Build it yourself

You need Node 22 or later, pnpm, Rust, and the Xcode command line tools on a Mac or the Visual Studio C++ build tools on Windows.

```bash
pnpm install
pnpm tauri dev
```

`pnpm check` runs the type checker, linters and all tests, the same as CI. `pnpm tauri build` makes an app for the system you are on. On a Mac it is signed only for that Mac, and macOS asks for the Accessibility permission again after each build, unless you sign with a certificate of your own by setting `APPLE_SIGNING_IDENTITY`.

### Where things are

```
src/                   interface (React)
  modules/<name>/      one folder per module, listed in modules/registry.ts
  floating/            windows shown over other apps: clipboard picker, translation, keyboard lock
  i18n/                every message, in English and Vietnamese
src-tauri/src/         backend (Rust)
  modules/             ports, system, clipboard, translate, speech, awake, keylock
  platform/mac, win    everything that calls macOS or Windows, behind the same functions
  preferences.rs       settings the backend enforces, such as consent to translate
e2e/windows/           installs the Windows app and uses it like a person would
```

To add a module, export a `DevModule` from `src/modules/<name>/index.ts`, add it to the registry, and add its id to `ModuleId` in both `src/lib/preferences.ts` and `src-tauri/src/preferences.rs`.

## Licence

[MIT](LICENSE). DevKit includes open source packages under [their own licences](src-tauri/resources/THIRD-PARTY-LICENSES.txt).

[Release steps](docs/RELEASING.md) · [Changes](CHANGELOG.md) · [Measured CPU and memory](docs/PERFORMANCE.md) · [Tiếng Việt](README.vi.md)
