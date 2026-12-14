//! mac-cleaner CLI. Safe by default: only `clean --yes` deletes.
use mac_cleaner::*;
use std::env;
use std::io::{self, Write};
use std::process::ExitCode;

fn print_scan(res: &[Found]) -> u64 {
    println!("{:<16} {:>10}  {}", "CACHE", "SIZE", "NOTE");
    let mut grand = 0;
    for f in res {
        grand += f.size;
        println!("{:<16} {:>10}  {}", f.name, human(f.size), f.note);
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
    for (rel, what, size) in review() {
        println!("{:<30} {:>10}  {}", rel, human(size), what);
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
    let (mut freed, mut failed) = (0u64, 0usize);
    for f in &res {
        let (b, errs) = clean(f);
        freed += b;
        failed += errs.len();
        for e in errs {
            eprintln!("[{}] could not delete {}", f.name, e);
        }
    }
    println!("Freed {}.{}", human(freed), if failed > 0 { format!(" {} item(s) failed (permissions or in use).", failed) } else { String::new() });
    ExitCode::SUCCESS
}

fn usage() {
    println!(
        "mac-cleaner {}\n\nUSAGE:\n  mac-cleaner scan [NAME...]          show cache sizes (default)\n  mac-cleaner clean [NAME...] [--yes] delete caches (dry run unless --yes)\n  mac-cleaner review                  list big non-cache folders (never deleted)\n  mac-cleaner list                    list cache names\n\nOnly built-in regenerable caches are ever deleted. For a window app, use MacCleaner.app.",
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
