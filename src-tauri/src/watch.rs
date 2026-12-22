use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use notify::event::EventKind;
use notify::{recommended_watcher, Event, RecommendedWatcher, RecursiveMode, Watcher};

use crate::error::AppError;
use crate::tree::IGNORED_DIRS;

/// Quiet period before a grouped filesystem change is reported.
pub const DEBOUNCE_WINDOW: Duration = Duration::from_millis(160);

/// Live filesystem watcher for the opened root.
pub struct WatcherHandle {
    stop: Arc<AtomicBool>,
    watcher: Option<RecommendedWatcher>,
    thread: Option<JoinHandle<()>>,
}

impl WatcherHandle {
    pub fn stop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        // Dropping the watcher closes the notify stream, which also releases the
        // callback's sender and wakes the debounce thread.
        self.watcher.take();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for WatcherHandle {
    fn drop(&mut self) {
        self.stop();
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct WatchBatch {
    dirs: Vec<String>,
    files: Vec<String>,
    git_changed: bool,
}

/// Start one recursive watcher for `root`, debounced before calling `on_change`,
/// with the affected directories, changed file paths and whether git metadata
/// changed.
pub fn start_watching(
    root: &Path,
    on_change: impl Fn(Vec<String>, Vec<String>, bool) + Send + 'static,
) -> Result<WatcherHandle, AppError> {
    let root = root.to_path_buf();
    let (tx, rx) = mpsc::channel::<WatchBatch>();
    let callback_root = root.clone();
    let mut watcher = recommended_watcher(move |result: notify::Result<Event>| match result {
        Ok(event) => {
            // Reads (for example opening a file in the editor) generate Access
            // events; ignoring them prevents self-triggered refresh loops.
            if matches!(event.kind, EventKind::Access(_)) {
                return;
            }
            let dirs = affected_dirs(&callback_root, &event.paths);
            let files = affected_files(&callback_root, &event.paths);
            let git_changed = event
                .paths
                .iter()
                .any(|path| is_git_metadata_path(&callback_root, path));
            if !dirs.is_empty() || !files.is_empty() || git_changed {
                let _ = tx.send(WatchBatch {
                    dirs,
                    files,
                    git_changed,
                });
            }
        }
        Err(error) => tracing::debug!(%error, "filesystem watcher error"),
    })
    .map_err(|error| {
        tracing::warn!(%error, "could not create watcher");
        AppError::WatchFailed
    })?;

    watcher
        .watch(&root, RecursiveMode::Recursive)
        .map_err(|error| {
            tracing::warn!(%error, path = %root.display(), "could not watch folder");
            AppError::WatchFailed
        })?;

    let stop = Arc::new(AtomicBool::new(false));
    let thread_stop = Arc::clone(&stop);
    let thread = thread::Builder::new()
        .name("neema-watch".into())
        .spawn(move || debounce_loop(rx, thread_stop, on_change))
        .map_err(|error| AppError::from_io(error, "spawn watcher thread"))?;

    Ok(WatcherHandle {
        stop,
        watcher: Some(watcher),
        thread: Some(thread),
    })
}

fn debounce_loop(
    rx: mpsc::Receiver<WatchBatch>,
    stop: Arc<AtomicBool>,
    on_change: impl Fn(Vec<String>, Vec<String>, bool),
) {
    let mut pending: BTreeSet<String> = BTreeSet::new();
    let mut pending_files: BTreeSet<String> = BTreeSet::new();
    let mut pending_git = false;
    let mut deadline: Option<Instant> = None;
    while !stop.load(Ordering::SeqCst) {
        let wait = match deadline {
            Some(deadline) => deadline
                .saturating_duration_since(Instant::now())
                .min(Duration::from_millis(50)),
            None => Duration::from_millis(50),
        };
        match rx.recv_timeout(wait) {
            Ok(batch) => {
                pending.extend(batch.dirs);
                pending_files.extend(batch.files);
                pending_git |= batch.git_changed;
                deadline = Some(Instant::now() + DEBOUNCE_WINDOW);
            }
            Err(RecvTimeoutError::Timeout) => {
                if let Some(due) = deadline {
                    if Instant::now() >= due {
                        let dirs: Vec<String> = std::mem::take(&mut pending).into_iter().collect();
                        let files: Vec<String> =
                            std::mem::take(&mut pending_files).into_iter().collect();
                        let git_changed = std::mem::replace(&mut pending_git, false);
                        deadline = None;
                        if !dirs.is_empty() || !files.is_empty() || git_changed {
                            on_change(dirs, files, git_changed);
                        }
                    }
                }
            }
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
}

/// Whether a changed path lives under the repository `.git` metadata folder.
pub fn is_git_metadata_path(root: &Path, path: &Path) -> bool {
    path.strip_prefix(root)
        .ok()
        .and_then(|relative| relative.components().next())
        .is_some_and(|component| component.as_os_str() == ".git")
}

/// Reduce changed paths to their parent directories, skipping ignored folders.
pub fn affected_dirs(root: &Path, paths: &[PathBuf]) -> Vec<String> {
    let mut dirs = BTreeSet::new();
    for path in paths {
        let Ok(relative) = path.strip_prefix(root) else {
            continue;
        };
        if relative.components().any(|component| {
            IGNORED_DIRS.contains(&component.as_os_str().to_string_lossy().as_ref())
        }) {
            continue;
        }
        let parent = match path.parent() {
            Some(parent) if parent.starts_with(root) => parent.to_path_buf(),
            _ => root.to_path_buf(),
        };
        if let Some(text) = parent.to_str() {
            dirs.insert(text.to_owned());
        }
    }
    dirs.into_iter().collect()
}

/// Reduce changed paths to the files the editor may have open, skipping
/// ignored folders and directories.
pub fn affected_files(root: &Path, paths: &[PathBuf]) -> Vec<String> {
    let mut files = BTreeSet::new();
    for path in paths {
        let Ok(relative) = path.strip_prefix(root) else {
            continue;
        };
        if relative.components().any(|component| {
            IGNORED_DIRS.contains(&component.as_os_str().to_string_lossy().as_ref())
        }) {
            continue;
        }
        if path.is_dir() {
            continue;
        }
        if let Some(text) = path.to_str() {
            files.insert(text.to_owned());
        }
    }
    files.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn maps_changed_paths_to_parent_dirs_and_skips_noisy_folders() {
        let root = PathBuf::from("/repo");
        let paths = vec![
            root.join("src/main.rs"),
            root.join("src/lib.rs"),
            root.join("README.md"),
            root.join(".git/index"),
            root.join("node_modules/pkg/index.js"),
        ];
        let dirs = affected_dirs(&root, &paths);
        assert_eq!(dirs, vec!["/repo".to_owned(), "/repo/src".to_owned()]);
        let files = affected_files(&root, &paths);
        assert_eq!(
            files,
            vec![
                "/repo/README.md".to_owned(),
                "/repo/src/lib.rs".to_owned(),
                "/repo/src/main.rs".to_owned()
            ]
        );
        assert!(is_git_metadata_path(&root, &root.join(".git/index")));
        assert!(!is_git_metadata_path(&root, &root.join("src/main.rs")));
    }

    #[test]
    fn watcher_reports_changes_and_stops_cleanly() {
        let unique = format!(
            "neema-watch-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|duration| duration.as_nanos())
                .unwrap_or(0)
        );
        let root = std::env::temp_dir().join(unique);
        fs::create_dir_all(&root).expect("create temp dir");
        let (tx, rx) = mpsc::channel::<(Vec<String>, Vec<String>, bool)>();
        let mut handle = start_watching(&root, move |dirs, files, git_changed| {
            let _ = tx.send((dirs, files, git_changed));
        })
        .expect("watcher should start");

        fs::write(root.join("hello.txt"), "hi").expect("write file");
        let (dirs, files, _) = rx
            .recv_timeout(Duration::from_secs(5))
            .expect("watcher should report change");
        let root_text = root.to_string_lossy();
        assert!(dirs.iter().any(|dir| dir.as_str() == root_text.as_ref()));
        assert!(files.iter().any(|file| file.ends_with("hello.txt")));
        handle.stop();
        fs::remove_dir_all(root).ok();
    }
}
