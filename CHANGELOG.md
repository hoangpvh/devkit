# Changes

Versions follow [Semantic Versioning](https://semver.org).

## Unreleased

First public version. Compared with 0.1.0, which was only used privately:

### Added

- English interface next to Vietnamese. It follows the language of macOS and can be changed in Settings.
- A short guide on first launch: where DevKit lives, what the Accessibility permission is for, what is kept and what is sent.
- Update checks. DevKit asks before installing, and refuses packages that are not signed with its key.
- Erase the whole clipboard history, including pinned items.
- Clear messages when something fails, with a way to try again.

### Changed

- Nothing is sent to the translation service until you agree. The backend enforces this, not only the interface.
- Vietnamese text is recognised on the Mac, so automatic translation sends it once instead of twice.
- A module that is off now stops all its background work, including its shortcut and the icon next to selected text.
- Password managers are ignored by default.
- Memory is shown the way macOS counts it, so a 16 GB Mac shows 16 GB.

### Fixed

- Translating from apps that hide their selection could lose files or a password you had just copied. The clipboard is now restored completely.
- Clipboard history could be lost if the Mac lost power while saving.
- Copied images had no size limit.
- A slow network could leave a translation waiting forever.
- A shortcut that was free again could still show as taken by another app.
