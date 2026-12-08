// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS Wiki Integration CLI

use sigmaos_wiki_integration::{
    AuthType, Repository, SyncEvent, SyncStatus, WikiIntegration, WikiPage,
};
use std::path::PathBuf;
use std::process::exit;

fn state_path() -> PathBuf {
    WikiIntegration::state_path()
}

fn load() -> WikiIntegration {
    let path = state_path();
    if path.exists() {
        if let Ok(m) = WikiIntegration::load_from(&path) {
            return m;
        }
    }
    WikiIntegration::new()
}

fn save(m: &WikiIntegration) -> Result<(), String> {
    m.save_to(&state_path())
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-wiki-integration <command> [args]");
    eprintln!("commands:");
    eprintln!("  add-repo <id> <name> <url> <branch> <auth>");
    eprintln!("  remove-repo <id>");
    eprintln!("  list-repos");
    eprintln!("  add-page <id> <title> <path> <hash>");
    eprintln!("  remove-page <id>");
    eprintln!("  list-pages");
    eprintln!("  add-sync-event <id> <repo_id> <status> <message>");
    eprintln!("  list-sync-events");
    eprintln!("  path");
    exit(2);
}

fn parse_auth_type(s: &str) -> AuthType {
    match s.to_lowercase().as_str() {
        "none" => AuthType::None,
        "token" => AuthType::Token,
        "ssh" => AuthType::SSH,
        "oauth" => AuthType::OAuth,
        _ => AuthType::None,
    }
}

fn parse_sync_status(s: &str) -> SyncStatus {
    match s.to_lowercase().as_str() {
        "idle" => SyncStatus::Idle,
        "syncing" => SyncStatus::Syncing,
        "success" => SyncStatus::Success,
        "failed" => SyncStatus::Failed,
        _ => SyncStatus::Idle,
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let mut mgr = load();
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "add-repo" => {
                if args.len() != 6 {
                    return Err("usage: sigmaos-wiki-integration add-repo <id> <name> <url> <branch> <auth>".into());
                }
                let repo = Repository {
                    id: args[1].clone(),
                    name: args[2].clone(),
                    url: args[3].clone(),
                    branch: args[4].clone(),
                    auth_type: parse_auth_type(&args[5]),
                    enabled: true,
                };
                mgr.add_repository(repo).map_err(|e| e.to_string())?;
                save(&mgr)?;
                println!("added repository '{}'", args[1]);
            }
            "remove-repo" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-wiki-integration remove-repo <id>".into());
                }
                mgr.remove_repository(&args[1]).map_err(|e| e.to_string())?;
                save(&mgr)?;
                println!("removed repository '{}'", args[1]);
            }
            "list-repos" => {
                for r in mgr.list_repositories() {
                    println!(
                        "{} — {} — {} — {} — {:?}",
                        r.id, r.name, r.url, r.branch, r.auth_type
                    );
                }
                println!("count: {}", mgr.repository_count());
            }
            "add-page" => {
                if args.len() != 5 {
                    return Err(
                        "usage: sigmaos-wiki-integration add-page <id> <title> <path> <hash>"
                            .into(),
                    );
                }
                let page = WikiPage {
                    id: args[1].clone(),
                    title: args[2].clone(),
                    path: args[3].clone(),
                    last_synced: std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_secs(),
                    last_hash: args[4].clone(),
                };
                mgr.add_page(page).map_err(|e| e.to_string())?;
                save(&mgr)?;
                println!("added page '{}'", args[1]);
            }
            "remove-page" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-wiki-integration remove-page <id>".into());
                }
                mgr.remove_page(&args[1]).map_err(|e| e.to_string())?;
                save(&mgr)?;
                println!("removed page '{}'", args[1]);
            }
            "list-pages" => {
                for p in mgr.list_pages() {
                    println!("{} — {} — {} — hash={}", p.id, p.title, p.path, p.last_hash);
                }
                println!("count: {}", mgr.page_count());
            }
            "add-sync-event" => {
                if args.len() != 5 {
                    return Err("usage: sigmaos-wiki-integration add-sync-event <id> <repo_id> <status> <message>".into());
                }
                let event = SyncEvent {
                    id: args[1].clone(),
                    repository_id: args[2].clone(),
                    status: parse_sync_status(&args[3]),
                    message: args[4].clone(),
                    timestamp: std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_secs(),
                };
                mgr.add_sync_event(event);
                save(&mgr)?;
                println!("added sync event '{}'", args[1]);
            }
            "list-sync-events" => {
                for e in mgr.list_sync_events() {
                    println!(
                        "{} — repo={} status={:?} — {}",
                        e.id, e.repository_id, e.status, e.message
                    );
                }
            }
            "path" => {
                println!("{}", state_path().display());
            }
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-wiki-integration: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
