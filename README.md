# Mac Cleaner

Finds and removes regenerable caches on macOS (Apple Silicon). Two ways to use it:

- **Mac Cleaner.app**: a window with checkboxes and a Clean button. Double-click, no Terminal.
- **mac-cleaner**: the same thing as a command-line tool.

It only deletes a built-in list of caches (pnpm, npm, pip, Homebrew, cargo, Chrome, Brave, Xcode DerivedData,
old app-updater downloads, Trash, ...). Big non-cache folders (Movies, Downloads, local AI models) are shown for
you to check yourself and are never deleted. Deletion is permanent and always asks first.

## Install the app

**Easiest (no macOS warning)**, paste this once in Terminal:

```sh
curl -fsSL https://raw.githubusercontent.com/tolakang/mac-cleaner/main/install.sh | bash
```

It installs **Mac Cleaner** into Applications and opens it. After that, open it like any app.

**Or download the DMG** from the Releases page, drag the app to Applications, and open it.
The app is not notarized (that needs a paid Apple Developer account), so macOS may say it cannot verify it:
click Done, then System Settings > Privacy & Security > scroll down > **Open Anyway**.

## Command line

```sh
mac-cleaner scan            # sizes of each cache
mac-cleaner clean           # dry run
mac-cleaner clean --yes     # delete (asks to confirm)
mac-cleaner clean pnpm pip --yes   # only some caches
mac-cleaner review          # big folders worth checking by hand
```

Get the binary from the Releases page (`mac-cleaner-aarch64-apple-darwin.tar.gz`) or `cargo build --release`.

## Build

```sh
cargo run --release --features gui --bin MacCleaner   # window app
./packaging/build-app.sh                              # on a Mac: .app, DMG and tarball in dist/
```

Pushing a tag like `v0.2.0` builds everything on GitHub and publishes a release.
