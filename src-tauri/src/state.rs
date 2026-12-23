use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};

use serde::{Deserialize, Serialize};
use tokio::sync::Mutex as AsyncMutex;

use crate::error::AppError;
use crate::pty::{PtySession, SessionId};
use crate::watch::WatcherHandle;

pub const MAX_RECENT_FOLDERS: usize = 8;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecentFolders {
    pub last_folder: Option<String>,
    pub recent_folders: Vec<String>,
}

impl RecentFolders {
    /// Put `folder` at the front of the recent list and remember it as last opened.
    pub fn record(&mut self, folder: &str) {
        self.last_folder = Some(folder.to_owned());
        self.recent_folders.retain(|entry| entry != folder);
        self.recent_folders.insert(0, folder.to_owned());
        self.recent_folders.truncate(MAX_RECENT_FOLDERS);
    }

    pub fn load(path: &Path) -> Self {
        fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> Result<(), AppError> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| AppError::from_io(error, "create config dir"))?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|error| {
            tracing::warn!(%error, "could not serialize recent folders");
            AppError::ConfigFailed
        })?;
        fs::write(path, json).map_err(|error| AppError::from_io(error, "write config"))
    }
}

/// Single owner of the opened root, live pty sessions, watcher, and recent list.
pub struct AppState {
    root: RwLock<Option<PathBuf>>,
    sessions: Mutex<HashMap<SessionId, Arc<PtySession>>>,
    watcher: Mutex<Option<WatcherHandle>>,
    recent: Mutex<RecentFolders>,
    config_path: Option<PathBuf>,
    next_session_id: AtomicU64,
    /// Serializes spawn, kill, and folder-switch operations across async commands.
    pub session_ops: AsyncMutex<()>,
}

impl AppState {
    pub fn new(config_path: Option<PathBuf>) -> Self {
        let recent = config_path
            .as_deref()
            .map(RecentFolders::load)
            .unwrap_or_default();
        Self {
            root: RwLock::new(None),
            sessions: Mutex::new(HashMap::new()),
            watcher: Mutex::new(None),
            recent: Mutex::new(recent),
            config_path,
            next_session_id: AtomicU64::new(1),
            session_ops: AsyncMutex::new(()),
        }
    }

    pub fn config_path(&self) -> Option<&Path> {
        self.config_path.as_deref()
    }

    pub fn next_session_id(&self) -> SessionId {
        SessionId(self.next_session_id.fetch_add(1, Ordering::SeqCst))
    }

    pub fn root(&self) -> Result<PathBuf, AppError> {
        self.root
            .read()
            .map_err(|_| AppError::Internal)?
            .clone()
            .ok_or(AppError::NoFolder)
    }

    pub fn set_root(&self, root: Option<PathBuf>) -> Result<(), AppError> {
        *self.root.write().map_err(|_| AppError::Internal)? = root;
        Ok(())
    }

    pub fn record_folder(&self, folder: &str) -> RecentFolders {
        let snapshot = match self.recent.lock() {
            Ok(mut recent) => {
                recent.record(folder);
                recent.clone()
            }
            Err(_) => RecentFolders::default(),
        };
        if let Some(path) = self.config_path.as_deref() {
            if let Err(error) = snapshot.save(path) {
                tracing::warn!(%error, "could not persist recent folders");
            }
        }
        snapshot
    }

    pub fn snapshot_recent(&self) -> RecentFolders {
        self.recent
            .lock()
            .map(|recent| recent.clone())
            .unwrap_or_default()
    }

    pub fn session(&self, id: SessionId) -> Option<Arc<PtySession>> {
        self.sessions
            .lock()
            .ok()
            .and_then(|sessions| sessions.get(&id).cloned())
    }

    pub fn store_session(&self, session: Arc<PtySession>) -> Result<(), AppError> {
        let id = session.id();
        self.sessions
            .lock()
            .map_err(|_| AppError::Internal)?
            .insert(id, session);
        Ok(())
    }

    /// Remove and return every live session, for folder switches and shutdown.
    pub fn take_sessions(&self) -> Vec<Arc<PtySession>> {
        self.sessions
            .lock()
            .map(|mut sessions| sessions.drain().map(|(_, session)| session).collect())
            .unwrap_or_default()
    }

    pub fn take_session_with_id(&self, id: SessionId) -> Option<Arc<PtySession>> {
        self.sessions.lock().ok()?.remove(&id)
    }

    pub fn replace_watcher(&self, watcher: Option<WatcherHandle>) -> Option<WatcherHandle> {
        match self.watcher.lock() {
            Ok(mut guard) => std::mem::replace(&mut *guard, watcher),
            Err(_) => watcher,
        }
    }

    /// Kill every shell and join its threads. Safe to call more than once.
    pub fn shutdown_sessions(&self) {
        for session in self.take_sessions() {
            session.shutdown();
        }
    }

    /// Stop watching the current folder. Safe to call more than once.
    pub fn stop_watcher(&self) {
        if let Some(watcher) = self.replace_watcher(None) {
            drop(watcher);
        }
    }

    pub fn shutdown(&self) {
        self.shutdown_sessions();
        self.stop_watcher();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pty::{ExitCallback, OutputCallback};

    #[test]
    fn keeps_multiple_sessions_and_shuts_them_all_down() {
        let state = AppState::new(None);
        let output: OutputCallback = Arc::new(|_, _| {});
        let exit: ExitCallback = Arc::new(|_, _| {});
        let first = PtySession::spawn(
            state.next_session_id(),
            &std::env::temp_dir(),
            80,
            24,
            Arc::clone(&output),
            Arc::clone(&exit),
        )
        .expect("first pty should spawn");
        let second = PtySession::spawn(
            state.next_session_id(),
            &std::env::temp_dir(),
            80,
            24,
            output,
            exit,
        )
        .expect("second pty should spawn");
        let (first_id, second_id) = (first.id(), second.id());
        assert_ne!(first_id, second_id);
        state.store_session(first).expect("store first");
        state.store_session(second).expect("store second");
        assert!(state.session(first_id).is_some());
        assert!(state.session(second_id).is_some());

        state.shutdown_sessions();
        assert!(state.session(first_id).is_none());
        assert!(state.session(second_id).is_none());
    }

    #[test]
    fn recent_folders_are_unique_newest_first_and_capped() {
        let mut recent = RecentFolders::default();
        recent.record("/a");
        recent.record("/b");
        recent.record("/a");
        assert_eq!(recent.last_folder.as_deref(), Some("/a"));
        assert_eq!(
            recent.recent_folders,
            vec!["/a".to_owned(), "/b".to_owned()]
        );

        for index in 0..20 {
            recent.record(&format!("/folder-{index}"));
        }
        assert_eq!(recent.recent_folders.len(), MAX_RECENT_FOLDERS);
        assert_eq!(recent.recent_folders[0], "/folder-19");
    }

    #[test]
    fn recent_folders_round_trip_through_disk() {
        let id = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("neema-state-{}-{id}", std::process::id()));
        let path = dir.join("state.json");
        let mut recent = RecentFolders::default();
        recent.record("/tmp/with space/ünïcode");
        recent.save(&path).expect("save");
        let loaded = RecentFolders::load(&path);
        assert_eq!(loaded, recent);
        fs::remove_dir_all(dir).ok();
    }
}
