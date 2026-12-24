# DevKit

A menu bar toolkit for developers on macOS. See what is holding a port and stop it, find what is slowing the Mac down, search what you copied, translate selected text, and lock the keyboard to clean it.

Built with Tauri 2, Rust, React and TypeScript. The interface is in English and Vietnamese.

![Ports, System and Clipboard modules](docs/images/modules.png)

*Screens shown with sample data.*

## What it does

| Module | |
|---|---|
| **Ports** | Lists listening TCP ports with the process, framework and project folder behind each one. Open it in the browser, copy the URL, or stop the process |
| **System** | CPU, memory, disk and network, plus the busiest apps with their helper processes grouped together. CPU and memory can also show in the menu bar |
| **Clipboard** | Keeps the last 200 copies, text with its formatting and images. Search, pin, and paste at the pointer. Skips items password managers mark as secret, and any app you choose |
| **Translate** | Select text in any app and click the icon that appears, or press the shortcut. Vietnamese ↔ English automatically, or into Japanese, Korean or Chinese. Reads text aloud with the voices built into macOS |
| **Utilities** | Lock the keyboard while you wipe it. Keep the Mac awake for a set time |

Every module can be turned off, and a module that is off does nothing in the background.

| Default shortcut | |
|---|---|
| ⌘ ⇧ Space | Open or hide DevKit |
| ⌘ ⇧ V | Clipboard at the pointer |
| ⌃ ⌥ T | Translate the selected text |

You can change all three in Settings.

## Requirements

A Mac with Apple silicon and macOS 13 or later.

## The Accessibility permission

macOS asks for this permission before an app may act on other apps. DevKit uses it to paste a clipboard item into the app you are using, to read the text you select so it can offer a translation, and to block the keyboard while it is locked. Everything else works without it.

## Privacy

DevKit has no account and no analytics. Clipboard history stays on your Mac. Text goes to an outside service, [MyMemory](https://mymemory.translated.net), only when you translate, and only after you have agreed. Read [what DevKit stores and sends](PRIVACY.md) before translating anything confidential.

## Build it yourself

You need Node 22 or later, pnpm, Rust and the Xcode command line tools.

```bash
pnpm install
pnpm tauri dev
```

`pnpm check` runs the type checker, linters and all tests, the same as CI. `pnpm tauri build` makes an app signed only for your Mac. macOS then asks for the Accessibility permission again after each build, unless you sign with a certificate of your own by setting `APPLE_SIGNING_IDENTITY`.

### Where things are

```
src/                   interface (React)
  modules/<name>/      one folder per module, listed in modules/registry.ts
  floating/            windows shown over other apps: clipboard picker, translation, keyboard lock
  i18n/                every message, in English and Vietnamese
src-tauri/src/         backend (Rust)
  modules/             ports, system, clipboard, translate, awake, keylock
  preferences.rs       settings the backend enforces, such as consent to translate
  panel.rs             non-activating windows that work over full-screen apps
```

To add a module, export a `DevModule` from `src/modules/<name>/index.ts`, add it to the registry, and add its id to `ModuleId` in both `src/lib/preferences.ts` and `src-tauri/src/preferences.rs`.

[Release steps](docs/RELEASING.md) · [Changes](CHANGELOG.md) · [Measured CPU and memory](docs/PERFORMANCE.md) · [Tiếng Việt](README.vi.md)
