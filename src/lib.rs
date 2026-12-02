// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-wiki-integration: Wiki integration component model.
//!
//! Wiki integration with repositories, page synchronization, authentication,
//! and change tracking.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum AuthType {
    None,
    Token,
    SSH,
    OAuth,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SyncStatus {
    Idle,
    Syncing,
    Success,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Repository {
    pub id: String,
    pub name: String,
    pub url: String,
    pub branch: String,
    pub auth_type: AuthType,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct WikiPage {
    pub id: String,
    pub title: String,
    pub path: String,
    pub last_synced: u64,
    pub last_hash: String,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SyncEvent {
    pub id: String,
    pub repository_id: String,
    pub status: SyncStatus,
    pub message: String,
    pub timestamp: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WikiIntegrationError {
    EmptyRepoName,
    EmptyRepoUrl,
    DuplicateRepo(String),
    RepoNotFound(String),
    EmptyPageTitle,
    EmptyPagePath,
    DuplicatePage(String),
    PageNotFound(String),
}

impl fmt::Display for WikiIntegrationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyRepoName => write!(f, "repository name must not be empty"),
            Self::EmptyRepoUrl => write!(f, "repository URL must not be empty"),
            Self::DuplicateRepo(id) => write!(f, "duplicate repository {id}"),
            Self::RepoNotFound(id) => write!(f, "repository not found {id}"),
            Self::EmptyPageTitle => write!(f, "page title must not be empty"),
            Self::EmptyPagePath => write!(f, "page path must not be empty"),
            Self::DuplicatePage(id) => write!(f, "duplicate page {id}"),
            Self::PageNotFound(id) => write!(f, "page not found {id}"),
        }
    }
}

impl std::error::Error for WikiIntegrationError {}

pub struct WikiIntegration {
    repositories: BTreeMap<String, Repository>,
    pages: BTreeMap<String, WikiPage>,
    sync_events: Vec<SyncEvent>,
}

impl WikiIntegration {
    pub fn new() -> Self {
        Self {
            repositories: BTreeMap::new(),
            pages: BTreeMap::new(),
            sync_events: Vec::new(),
        }
    }

    pub fn add_repository(&mut self, repo: Repository) -> Result<(), WikiIntegrationError> {
        if repo.name.trim().is_empty() {
            return Err(WikiIntegrationError::EmptyRepoName);
        }
        if repo.url.trim().is_empty() {
            return Err(WikiIntegrationError::EmptyRepoUrl);
        }
        let id = repo.id.clone();
        if self.repositories.contains_key(&id) {
            return Err(WikiIntegrationError::DuplicateRepo(id.clone()));
        }
        self.repositories.insert(id, repo);
        Ok(())
    }

    pub fn remove_repository(&mut self, id: &str) -> Result<(), WikiIntegrationError> {
        if !self.repositories.contains_key(id) {
            return Err(WikiIntegrationError::RepoNotFound(id.into()));
        }
        self.repositories.remove(id);
        Ok(())
    }

    pub fn get_repository(&self, id: &str) -> Option<&Repository> {
        self.repositories.get(id)
    }

    pub fn list_repositories(&self) -> impl Iterator<Item = &Repository> {
        self.repositories.values()
    }

    pub fn repository_count(&self) -> usize {
        self.repositories.len()
    }

    pub fn add_page(&mut self, page: WikiPage) -> Result<(), WikiIntegrationError> {
        if page.title.trim().is_empty() {
            return Err(WikiIntegrationError::EmptyPageTitle);
        }
        if page.path.trim().is_empty() {
            return Err(WikiIntegrationError::EmptyPagePath);
        }
        let id = page.id.clone();
        if self.pages.contains_key(&id) {
            return Err(WikiIntegrationError::DuplicatePage(id.clone()));
        }
        self.pages.insert(id, page);
        Ok(())
    }

    pub fn remove_page(&mut self, id: &str) -> Result<(), WikiIntegrationError> {
        if !self.pages.contains_key(id) {
            return Err(WikiIntegrationError::PageNotFound(id.into()));
        }
        self.pages.remove(id);
        Ok(())
    }

    pub fn get_page(&self, id: &str) -> Option<&WikiPage> {
        self.pages.get(id)
    }

    pub fn list_pages(&self) -> impl Iterator<Item = &WikiPage> {
        self.pages.values()
    }

    pub fn page_count(&self) -> usize {
        self.pages.len()
    }

    pub fn add_sync_event(&mut self, event: SyncEvent) {
        self.sync_events.push(event);
    }

    pub fn list_sync_events(&self) -> &[SyncEvent] {
        &self.sync_events
    }

    pub fn state_path() -> PathBuf {
        if let Ok(p) = std::env::var("SIGMAOS_WIKI_FILE") {
            return PathBuf::from(p);
        }
        let base = std::env::var("XDG_STATE_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                let mut p = std::env::var("HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|_| PathBuf::from("/tmp"));
                p.push(".local/state");
                p
            });
        base.join("sigmaos/wiki-integration.json")
    }

    pub fn save_to(&self, path: &PathBuf) -> Result<(), String> {
        #[derive(serde::Serialize, serde::Deserialize)]
        struct Disk {
            repositories: BTreeMap<String, Repository>,
            pages: BTreeMap<String, WikiPage>,
            sync_events: Vec<SyncEvent>,
        }
        let d = Disk {
            repositories: self.repositories.clone(),
            pages: self.pages.clone(),
            sync_events: self.sync_events.clone(),
        };
        let j = serde_json::to_string_pretty(&d).map_err(|e| e.to_string())?;
        if let Some(p) = path.parent() {
            std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        // Atomic write via sibling temp file + rename; owner-only mode —
        // wiki sync state must not be world-writable state.
        let mut tmp = path.clone().into_os_string();
        tmp.push(".tmp");
        let tmp = PathBuf::from(tmp);
        std::fs::write(&tmp, j).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600))
                .map_err(|e| e.to_string())?;
        }
        std::fs::rename(&tmp, path).map_err(|e| e.to_string())
    }

    pub fn load_from(path: &PathBuf) -> Result<Self, String> {
        #[derive(serde::Serialize, serde::Deserialize)]
        struct Disk {
            repositories: BTreeMap<String, Repository>,
            pages: BTreeMap<String, WikiPage>,
            sync_events: Vec<SyncEvent>,
        }
        let txt = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let d: Disk = serde_json::from_str(&txt).map_err(|e| e.to_string())?;
        Ok(Self {
            repositories: d.repositories,
            pages: d.pages,
            sync_events: d.sync_events,
        })
    }
}

impl Default for WikiIntegration {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create() {
        let m = WikiIntegration::new();
        assert_eq!(m.repository_count(), 0);
        assert_eq!(m.page_count(), 0);
    }

    #[test]
    fn test_add_repository() {
        let mut m = WikiIntegration::new();
        let repo = Repository {
            id: "r1".into(),
            name: "sigmaos-wiki".into(),
            url: "https://github.com/AaryanSinghChauhan09/sigmaos-wiki-staging".into(),
            branch: "main".into(),
            auth_type: AuthType::Token,
            enabled: true,
        };
        m.add_repository(repo).unwrap();
        assert_eq!(m.repository_count(), 1);
    }

    #[test]
    fn test_empty_name_rejected() {
        let mut m = WikiIntegration::new();
        let repo = Repository {
            id: "r1".into(),
            name: "".into(),
            url: "https://github.com".into(),
            branch: "main".into(),
            auth_type: AuthType::None,
            enabled: true,
        };
        assert!(m.add_repository(repo).is_err());
    }

    #[test]
    fn test_add_page() {
        let mut m = WikiIntegration::new();
        let page = WikiPage {
            id: "p1".into(),
            title: "Home".into(),
            path: "Home.md".into(),
            last_synced: 1,
            last_hash: "abc123".into(),
        };
        m.add_page(page).unwrap();
        assert_eq!(m.page_count(), 1);
    }

    #[test]
    fn test_empty_path_rejected() {
        let mut m = WikiIntegration::new();
        let page = WikiPage {
            id: "p1".into(),
            title: "Home".into(),
            path: "".into(),
            last_synced: 1,
            last_hash: "abc123".into(),
        };
        assert!(m.add_page(page).is_err());
    }

    #[test]
    fn test_sync_events() {
        let mut m = WikiIntegration::new();
        let event = SyncEvent {
            id: "e1".into(),
            repository_id: "r1".into(),
            status: SyncStatus::Success,
            message: "Synced successfully".into(),
            timestamp: 1,
        };
        m.add_sync_event(event);
        assert_eq!(m.list_sync_events().len(), 1);
    }

    #[test]
    fn test_persistence() {
        let mut m = WikiIntegration::new();
        let repo = Repository {
            id: "r1".into(),
            name: "sigmaos-wiki".into(),
            url: "https://github.com/AaryanSinghChauhan09/sigmaos-wiki-staging".into(),
            branch: "main".into(),
            auth_type: AuthType::Token,
            enabled: true,
        };
        m.add_repository(repo).unwrap();
        let path = PathBuf::from("/tmp/test-wiki.json");
        m.save_to(&path).unwrap();
        let m2 = WikiIntegration::load_from(&path).unwrap();
        assert_eq!(m2.repository_count(), 1);
        std::fs::remove_file(path).ok();
    }
}
