//! Core logic for mac-cleaner (shared by the CLI and the GUI app).
//!
//! Safe by default: `scan` and `clean` only report. Deleting needs `clean --yes`.
//! Only the built-in "safe" cache locations are ever deleted. "Review" locations
//! (big folders that are not caches) are listed but never touched.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

pub struct Target {
    pub name: &'static str,
    /// Paths relative to $HOME. A trailing "/*" means "each child of this directory".
    pub paths: &'static [&'static str],
    pub note: &'static str,
}

/// Regenerable caches: apps rebuild them, the only cost is a slower first launch.
pub const SAFE: &[Target] = &[
    Target { name: "pnpm", paths: &["Library/Caches/pnpm", ".local/share/pnpm/store"], note: "package store, re-downloads on install" },
    Target { name: "npm", paths: &[".npm/_cacache"], note: "npm download cache" },
    Target { name: "yarn", paths: &["Library/Caches/Yarn", ".yarn/cache"], note: "yarn cache" },
    Target { name: "bun", paths: &["Library/Caches/bun", ".bun/install/cache"], note: "bun install cache" },
    Target { name: "pip", paths: &["Library/Caches/pip"], note: "python wheel cache" },
    Target { name: "homebrew", paths: &["Library/Caches/Homebrew"], note: "downloaded bottles" },
    Target { name: "cargo", paths: &[".cargo/registry/cache", ".cargo/git/checkouts"], note: "crate downloads" },
    Target { name: "chrome", paths: &["Library/Caches/Google/Chrome"], note: "quit Chrome first" },
    Target { name: "brave", paths: &["Library/Caches/BraveSoftware"], note: "quit Brave first" },
    Target { name: "android-studio", paths: &["Library/Caches/Google/AndroidStudio*"], note: "IDE caches" },
    Target { name: "node-gyp", paths: &["Library/Caches/node-gyp"], note: "native build headers" },
    Target { name: "playwright", paths: &["Library/Caches/ms-playwright*"], note: "browser driver cache" },
    Target { name: "copilot", paths: &["Library/Caches/copilot", "Library/Caches/github-copilot-*", "Library/Caches/copilot-desktop-gh-*"], note: "old Copilot downloads" },
    Target { name: "xcode-derived", paths: &["Library/Developer/Xcode/DerivedData"], note: "Xcode build output" },
    Target { name: "updaters", paths: &["Library/Caches/*-updater"], note: "old downloaded app installers" },
    Target { name: "trash", paths: &[".Trash/*"], note: "already-deleted files" },
];

/// Big places that are NOT caches. Listed only, never deleted.
pub const REVIEW: &[(&str, &str)] = &[
    ("Movies", "videos and exports"),
    ("Downloads", "downloaded files"),
    (".lmstudio", "local AI models"),
    (".mlx-serve", "local AI models"),
    (".ollama", "local AI models"),
    ("Library/Application Support", "app data (check per app)"),
    ("Library/Containers", "sandboxed app data"),
    ("Library/Mail", "your mail"),
];

pub fn home() -> PathBuf {
    PathBuf::from(env::var("HOME").unwrap_or_else(|_| "/".into()))
}

/// Total size in bytes. Does not follow symlinks. Unreadable entries are skipped.
pub fn dir_size(p: &Path) -> u64 {
    let md = match fs::symlink_metadata(p) {
        Ok(m) => m,
        Err(_) => return 0,
    };
    if md.is_file() || md.file_type().is_symlink() {
        return md.len();
    }
    let mut total = 0;
    if let Ok(rd) = fs::read_dir(p) {
        for e in rd.flatten() {
            total += dir_size(&e.path());
        }
    }
    total
}

/// Match a single path component against a pattern with at most one '*'.
fn glob_match(pat: &str, name: &str) -> bool {
    match pat.split_once('*') {
        None => pat == name,
        Some((a, b)) => name.len() >= a.len() + b.len() && name.starts_with(a) && name.ends_with(b),
    }
}

/// Expand a path relative to home. Wildcards allowed in the last component only.
fn expand(rel: &str) -> Vec<PathBuf> {
    let full = home().join(rel);
    let last = full.file_name().and_then(|s| s.to_str()).unwrap_or("").to_string();
    if !last.contains('*') {
        return if fs::symlink_metadata(&full).is_ok() { vec![full] } else { vec![] };
    }
    let parent = match full.parent() {
        Some(p) => p,
        None => return vec![],
    };
    let mut out = vec![];
    if let Ok(rd) = fs::read_dir(parent) {
        for e in rd.flatten() {
            if let Some(n) = e.file_name().to_str() {
                if glob_match(&last, n) {
                    out.push(e.path());
                }
            }
        }
    }
    out.sort();
    out
}

pub fn human(b: u64) -> String {
    const U: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut v = b as f64;
    let mut i = 0;
    while v >= 1024.0 && i < U.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    if i == 0 { format!("{} B", b) } else { format!("{:.1} {}", v, U[i]) }
}

/// Refuse to ever delete anything outside the user's home or at a dangerous depth.
pub fn is_safe_to_delete(p: &Path) -> bool {
    let h = home();
    p.starts_with(&h) && p != h && p.components().count() > h.components().count() + 1
}

pub struct Found {
    pub name: &'static str,
    pub note: &'static str,
    pub items: Vec<(PathBuf, u64)>,
    pub size: u64,
}

/// Scan the built-in cache list. Empty `selected` means all of them. Biggest first.
pub fn scan(selected: &[String]) -> Vec<Found> {
    let mut res = vec![];
    for t in SAFE {
        if !selected.is_empty() && !selected.iter().any(|s| s == t.name) {
            continue;
        }
        let mut items = vec![];
        for rel in t.paths {
            for p in expand(rel) {
                let s = dir_size(&p);
                if s > 0 {
                    items.push((p, s));
                }
            }
        }
        if !items.is_empty() {
            let size = items.iter().map(|x| x.1).sum();
            res.push(Found { name: t.name, note: t.note, items, size });
        }
    }
    res.sort_by_key(|f| std::cmp::Reverse(f.size));
    res
}

/// Delete one cache entry. Returns (bytes freed, error messages).
pub fn clean(f: &Found) -> (u64, Vec<String>) {
    let (mut freed, mut errs) = (0u64, vec![]);
    for (p, s) in &f.items {
        if !is_safe_to_delete(p) {
            errs.push(format!("skipped unsafe path {}", p.display()));
            continue;
        }
        let r = match fs::symlink_metadata(p) {
            Ok(m) if m.is_dir() => fs::remove_dir_all(p),
            Ok(_) => fs::remove_file(p),
            Err(e) => Err(e),
        };
        match r {
            Ok(()) => freed += s,
            Err(e) => errs.push(format!("{}: {}", p.display(), e)),
        }
    }
    (freed, errs)
}

/// Big non-cache folders: (relative path, description, size). Never deleted.
pub fn review() -> Vec<(&'static str, &'static str, u64)> {
    REVIEW
        .iter()
        .filter_map(|(rel, what)| {
            let p = home().join(rel);
            fs::symlink_metadata(&p).ok().map(|_| (*rel, *what, dir_size(&p)))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn globs() {
        assert!(glob_match("*-updater", "foo-updater"));
        assert!(glob_match("github-copilot-*", "github-copilot-sdk"));
        assert!(!glob_match("pnpm", "pnpm2"));
    }
    #[test]
    fn safety() {
        assert!(!is_safe_to_delete(Path::new("/")));
        assert!(!is_safe_to_delete(&home()));
        assert!(!is_safe_to_delete(&home().join("Library")));
        assert!(is_safe_to_delete(&home().join("Library/Caches")));
    }
    #[test]
    fn sizes() {
        assert_eq!(human(0), "0 B");
        assert_eq!(human(1536), "1.5 KB");
    }
}
