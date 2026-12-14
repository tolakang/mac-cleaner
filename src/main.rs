//! mac-cleaner: scan and clean regenerable caches on macOS.
//!
//! Safe by default: `scan` and `clean` only report. Deleting needs `clean --yes`.
//! Only the built-in "safe" cache locations are ever deleted. "Review" locations
//! (big folders that are not caches) are listed but never touched.

use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

struct Target {
    name: &'static str,
    /// Paths relative to $HOME. A trailing "/*" means "each child of this directory".
    paths: &'static [&'static str],
    note: &'static str,
}

/// Regenerable caches: apps rebuild them, the only cost is a slower first launch.
const SAFE: &[Target] = &[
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
const REVIEW: &[(&str, &str)] = &[
    ("Movies", "videos and exports"),
    ("Downloads", "downloaded files"),
    (".lmstudio", "local AI models"),
    (".mlx-serve", "local AI models"),
    (".ollama", "local AI models"),
    ("Library/Application Support", "app data (check per app)"),
    ("Library/Containers", "sandboxed app data"),
    ("Library/Mail", "your mail"),
];

fn home() -> PathBuf {
    PathBuf::from(env::var("HOME").unwrap_or_else(|_| "/".into()))
}

/// Total size in bytes. Does not follow symlinks. Unreadable entries are skipped.
fn dir_size(p: &Path) -> u64 {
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

fn human(b: u64) -> String {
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
fn is_safe_to_delete(p: &Path) -> bool {
    let h = home();
    p.starts_with(&h) && p != h && p.components().count() > h.components().count() + 1
}

fn scan(selected: &[String]) -> Vec<(&'static Target, Vec<(PathBuf, u64)>)> {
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
            res.push((t, items));
        }
    }
    res.sort_by_key(|(_, v)| std::cmp::Reverse(v.iter().map(|x| x.1).sum::<u64>()));
    res
}

fn print_scan(res: &[(&Target, Vec<(PathBuf, u64)>)]) -> u64 {
    println!("{:<16} {:>10}  {}", "CACHE", "SIZE", "NOTE");
    let mut grand = 0;
    for (t, items) in res {
        let s: u64 = items.iter().map(|x| x.1).sum();
        grand += s;
        println!("{:<16} {:>10}  {}", t.name, human(s), t.note);
    }
    println!("{:<16} {:>10}", "TOTAL", human(grand));
    grand
}

fn cmd_scan(selected: &[String]) {
    let res = scan(selected);
    if res.is_empty() {
        println!("Nothing to clean.");
    } else {
        print_scan(&res);
        println!("\nRun `mac-cleaner clean --yes` to delete these (permanent, skips Trash).");
    }
}

fn cmd_review() {
    println!("{:<30} {:>10}  {}", "FOLDER (never auto-deleted)", "SIZE", "WHAT");
    for (rel, what) in REVIEW {
        let p = home().join(rel);
        if fs::symlink_metadata(&p).is_ok() {
            println!("{:<30} {:>10}  {}", rel, human(dir_size(&p)), what);
        }
    }
    println!("\nThese are not caches. Check them yourself and delete in Finder if unwanted.");
}

fn cmd_clean(selected: &[String], yes: bool) -> ExitCode {
    let res = scan(selected);
    if res.is_empty() {
        println!("Nothing to clean.");
        return ExitCode::SUCCESS;
    }
    let total = print_scan(&res);
    if !yes {
        println!("\nDry run: nothing deleted. Re-run with --yes to delete.");
        return ExitCode::SUCCESS;
    }
    print!("\nPermanently delete {} of cache files? [y/N] ", human(total));
    let _ = io::stdout().flush();
    let mut ans = String::new();
    let _ = io::stdin().read_line(&mut ans);
    if !ans.trim().eq_ignore_ascii_case("y") {
        println!("Cancelled.");
        return ExitCode::SUCCESS;
    }
    let (mut freed, mut failed) = (0u64, 0u32);
    for (t, items) in &res {
        for (p, s) in items {
            if !is_safe_to_delete(p) {
                eprintln!("skip (unsafe path): {}", p.display());
                continue;
            }
            let md = fs::symlink_metadata(p);
            let r = match md {
                Ok(m) if m.is_dir() => fs::remove_dir_all(p),
                Ok(_) => fs::remove_file(p),
                Err(e) => Err(e),
            };
            match r {
                Ok(()) => freed += s,
                Err(e) => {
                    failed += 1;
                    eprintln!("[{}] could not delete {}: {}", t.name, p.display(), e);
                }
            }
        }
    }
    println!("Freed {}.{}", human(freed), if failed > 0 { format!(" {} item(s) failed (permissions or in use).", failed) } else { String::new() });
    ExitCode::SUCCESS
}

fn usage() {
    println!(
        "mac-cleaner {}\n\nUSAGE:\n  mac-cleaner scan [NAME...]         show cache sizes (default)\n  mac-cleaner clean [NAME...] [--yes] delete caches (dry run unless --yes)\n  mac-cleaner review                 list big non-cache folders (never deleted)\n  mac-cleaner list                   list cache names\n\nOnly built-in regenerable caches are ever deleted.",
        env!("CARGO_PKG_VERSION")
    );
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let yes = args.iter().any(|a| a == "--yes" || a == "-y");
    let names: Vec<String> = args.iter().skip(1).filter(|a| !a.starts_with('-')).cloned().collect();
    match args.first().map(|s| s.as_str()) {
        None | Some("scan") => cmd_scan(&names),
        Some("clean") => return cmd_clean(&names, yes),
        Some("review") => cmd_review(),
        Some("list") => SAFE.iter().for_each(|t| println!("{:<16} {}", t.name, t.note)),
        Some("-h") | Some("--help") | Some("help") => usage(),
        Some(x) => {
            eprintln!("unknown command: {x}\n");
            usage();
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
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
