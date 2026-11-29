#![forbid(unsafe_code)]
//! sigmaos-wiki-integration — SigmaOS wiki staging repo manager.

use std::env;
use std::path::PathBuf;
use std::process::{exit, Command};

fn wiki_dir() -> PathBuf {
    if let Some(d) = env::var_os("SIGMAOS_WIKI_DIR") {
        return PathBuf::from(d);
    }
    let home = env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/"));
    home.join("sigmaos-work/sigmaos-wiki-staging")
}

fn git(args: &[&str]) -> i32 {
    let dir = wiki_dir();
    if !dir.join(".git").exists() {
        eprintln!("sigmaos-wiki-integration: not a git repo: {}", dir.display());
        return 1;
    }
    match Command::new("git").arg("-C").arg(&dir).args(args).status() {
        Ok(s) => s.code().unwrap_or(1),
        Err(e) => { eprintln!("sigmaos-wiki-integration: git failed: {e}"); 1 }
    }
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-wiki-integration <command>");
    eprintln!("commands:");
    eprintln!("  status    git status of the wiki staging repo");
    eprintln!("  pull      git pull");
    eprintln!("  push      git push");
    eprintln!("  sync      pull then push");
    eprintln!("  log [n]   recent commits (default 10)");
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() { usage(); }
    let code = match args[0].as_str() {
        "status" => git(&["status", "--short", "--branch"]),
        "pull" => git(&["pull", "--ff-only"]),
        "push" => git(&["push"]),
        "sync" => {
            let p = git(&["pull", "--ff-only"]);
            if p != 0 { p } else { git(&["push"]) }
        }
        "log" => {
            let n = args.get(1).map(|s| s.as_str()).unwrap_or("10");
            let owned = ["-n", n];
            git(&["log", "--oneline", owned[0], owned[1]])
        }
        other => { eprintln!("sigmaos-wiki-integration: unknown command: {other}"); usage(); }
    };
    exit(code);
}
