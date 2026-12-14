# mac-cleaner

A small Rust command-line tool that finds and removes regenerable caches on macOS (Apple Silicon).

Safe by default: it only reports unless you pass `--yes` and confirm. It deletes only a built-in list of caches
(pnpm, npm, pip, Homebrew, cargo, Chrome, Brave, Xcode DerivedData, old app-updater downloads, Trash, ...).
Big non-cache folders (Movies, Downloads, local AI models) are listed by `review` and never deleted.

## Install

**Easiest (no Gatekeeper warning):**

```sh
curl -fsSL https://raw.githubusercontent.com/tolakang/mac-cleaner/main/install.sh | bash
```

The DMG and tarball are not notarized, so macOS blocks them when downloaded in a browser.
If you use the DMG: click Done, then System Settings > Privacy & Security > Open Anyway.

**DMG:** download `mac-cleaner-aarch64.dmg` from the Releases page, open it, and double-click `Install.command`
(right-click > Open the first time, since it is not notarized).

**Or the tarball:** download `mac-cleaner-aarch64-apple-darwin.tar.gz`, then:

```sh
tar xzf mac-cleaner-aarch64-apple-darwin.tar.gz
xattr -d com.apple.quarantine mac-cleaner   # binary is not notarized
sudo mv mac-cleaner /usr/local/bin/
```

Or build it yourself: `cargo build --release` (binary in `target/release/mac-cleaner`).

## Use

```sh
mac-cleaner scan            # sizes of each cache
mac-cleaner clean           # dry run
mac-cleaner clean --yes     # delete (asks to confirm, permanent, skips Trash)
mac-cleaner clean pnpm pip --yes   # only some caches
mac-cleaner review          # big folders worth checking by hand
mac-cleaner list            # cache names
```

Quit apps like Chrome before cleaning their caches. Deleted files cannot be restored.
