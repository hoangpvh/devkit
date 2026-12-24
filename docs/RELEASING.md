# Releasing DevKit

A release is a disk image and a Windows installer for new users, a signed archive for the Mac updater, and `latest.json`, which tells installed copies that a new version exists. `pnpm release` puts them all into `release/v<version>/`. It never uploads anything.

The Mac app is built on your Mac, because its signature lives there. The Windows installer is the one CI built, installed and used for the same commit. `pnpm release` downloads it and signs it for the updater, so the signing key never leaves your Mac.

## Once, before the first release

### 1. The update signing key

Installed copies only accept updates signed with this key. **If it is lost, nobody who already installed DevKit can be updated again.** If it leaks, someone else can sign updates.

Create it yourself, and choose the password when asked:

```bash
pnpm tauri signer generate -w ~/.tauri/devkit.key
```

Keep the key file and its password in your password manager, plus one more copy that is not on this Mac. Neither belongs in the repository, and `.gitignore` already excludes `*.key`.

Put the contents of `~/.tauri/devkit.key.pub` in `plugins.updater.pubkey` in `src-tauri/tauri.conf.json`, and set the address:

```json
"endpoints": ["https://github.com/hoangpvh/devkit/releases/latest/download/latest.json"]
```

The release script stops if either is missing, because a copy released without them can never update itself.

### 2. The project addresses

Settings → About links to the website, the privacy page and the issue tracker. Both addresses are in `src-tauri/Cargo.toml`, under `[package]`:

```toml
homepage = "https://hoangpvh.github.io/devkit/"
repository = "https://github.com/hoangpvh/devkit"
```

If the repository moves, change them there and in `site/index.html`, both READMEs and the updater address in `src-tauri/tauri.conf.json`. Copies already installed keep asking the old address, so keep its redirect alive.

### 3. The app signature

macOS ties the Accessibility permission to the app's signature, so every release must be signed with the same certificate.

| | Apple Developer ID | Self-signed `DevKit Local` |
|---|---|---|
| Cost | 99 USD a year | Free |
| First launch | A normal "downloaded from the Internet" question | Blocked, until people choose Open Anyway in System Settings → Privacy & Security and enter their password |

Moving from self-signed to Developer ID later works, but everyone has to grant the Accessibility permission once more.

With a Developer ID, set these before `pnpm release`, and Tauri signs and notarizes the app:

```bash
export APPLE_SIGNING_IDENTITY="Developer ID Application: <name> (<team>)"
export APPLE_API_ISSUER="<issuer id>" APPLE_API_KEY="<key id>" APPLE_API_KEY_PATH="<path to the .p8 file>"
```

Without them the script uses `DevKit Local` from the login keychain. Back that certificate up as well: a new certificate with the same name is still a different signature.

### 4. Windows

The Windows installer has no code signature. Windows shows "Windows protected your PC" until people choose More info → Run anyway. A certificate costs money every year. To add one, sign the installer in CI before it is uploaded as `windows-installer`.

## Every release

1. Set the same version in `package.json` and `src-tauri/Cargo.toml`.
2. In `CHANGELOG.md`, name the new section `<version> - <date>`. Users see this text in the update notice.
3. Commit and push, and wait until CI passes. Look at the `windows-pictures` it leaves behind. Then build:

   ```bash
   TAURI_SIGNING_PRIVATE_KEY=~/.tauri/devkit.key pnpm release
   ```

   It asks for the password of the update key and stops if the key does not match the one built into the app. When macOS asks whether codesign may use `DevKit Local`, enter your login password and choose Allow.

4. Rehearse the update: install the previous release, serve the new files locally, and update to them.
5. Tag and publish:

   ```bash
   git tag v<version> && git push origin main v<version>
   ```

   ```bash
   gh release create v<version> release/v<version>/* --title "DevKit <version>" --notes "$(jq -r .notes release/v<version>/latest.json)"
   ```

6. Download the disk image and the Windows installer from the public page with a browser, so that the system marks them as downloaded. Install each on an account that never had DevKit, go through the first launch, and try every module.
7. On a Mac and a Windows computer with the previous version, choose Settings → Check now and install the update.

Only call a version released after steps 6 and 7.

Publishing a release also puts `site/` on the [download page](https://hoangpvh.github.io/devkit/). To change the page between releases, push to `main` and run the **Download page** workflow by hand.

## If a release is bad

Copies that already updated cannot go back, because the updater refuses older versions. Fix the problem and publish a higher version. To stop more people from getting the bad one, mark its GitHub release as a pre-release: the `latest` address then points to the previous version again.
