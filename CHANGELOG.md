# Changes

Versions follow [Semantic Versioning](https://semver.org).

## 1.1.0 - unreleased

### Added

- DevKit for Windows 10 and 11, with all five modules, updates and uninstall from Settings.

## 1.0.1 - 2026-12-24

### Fixed

- Updated Tauri, the framework DevKit is built on, to 2.13.1. It fixes a possible freeze and a possible crash of the menu bar icon.

### Changed

- The hints for translating now say that tapping Shift works like clicking the icon, and that the shortcut is for apps where no icon appears.
- Updated the other open source packages.

## 1.0.0 - 2026-12-24

First public version. Compared with 0.1.0, which was only used privately:

### Added

- English interface next to Vietnamese. It follows the language of macOS and can be changed in Settings.
- A short guide on first launch: where DevKit lives, what the Accessibility permission is for, what is kept and what is sent.
- Update checks. DevKit asks before installing, and refuses packages that are not signed with its key.
- Erase the whole clipboard history, including pinned items.
- Clear messages when something fails, with a way to try again.
- Uninstall from Settings. It removes the app, its login item and everything it saved.
- Links to the licences of the open source packages DevKit is built with.

### Changed

- Nothing is sent to the translation service until you agree. The backend enforces this, not only the interface.
- Vietnamese text is recognised on the Mac, so automatic translation sends it once instead of twice.
- A module that is off now stops all its background work: its shortcut, the icon next to selected text, menu bar numbers and keeping the Mac awake.
- Reading aloud says when the Mac has no voice for a language instead of using the wrong one.
- Password managers are ignored by default.
- Memory is shown the way macOS counts it, so a 16 GB Mac shows 16 GB.

### Fixed

- Translating from apps that hide their selection could lose files or a password you had just copied. The clipboard is now restored completely.
- Clipboard history could be lost if the Mac lost power while saving.
- Copied images had no size limit.
- The folder of a process was shown back to front.
- A slow network could leave a translation waiting forever.
- A shortcut that was free again could still show as taken by another app.
