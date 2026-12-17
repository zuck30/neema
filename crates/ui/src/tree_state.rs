use std::collections::{HashMap, HashSet};

use leptos::prelude::*;
use wasm_bindgen_futures::spawn_local;

use crate::tauri_api::{self, TreeEntry};

pub const PAGE_SIZE: usize = 500;
pub const TREE_INDENT_PX: usize = 14;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntryState {
    pub entry: TreeEntry,
    pub expanded: bool,
    pub loading: bool,
    pub error: Option<String>,
    pub children: Option<Vec<String>>,
    pub total: usize,
    pub has_more: bool,
}

impl EntryState {
    fn new(entry: TreeEntry) -> Self {
        Self {
            entry,
            expanded: false,
            loading: false,
            error: None,
            children: None,
            total: 0,
            has_more: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RowKind {
    Entry {
        path: String,
        name: String,
        is_dir: bool,
        is_symlink: bool,
        expanded: bool,
        loading: bool,
    },
    Message {
        text: String,
    },
    LoadMore {
        path: String,
        loading: bool,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub depth: usize,
    pub kind: RowKind,
}

/// Flatten the expanded parts of the tree into render rows.
///
/// Keeping this pure makes expand/collapse, empty, loading, and error states
/// testable without a browser.
pub fn visible_rows(nodes: &HashMap<String, EntryState>, roots: &[String]) -> Vec<Row> {
    let mut rows = Vec::new();
    for root in roots {
        walk(nodes, root, 0, &mut rows);
    }
    rows
}

fn walk(nodes: &HashMap<String, EntryState>, path: &str, depth: usize, rows: &mut Vec<Row>) {
    let Some(node) = nodes.get(path) else {
        return;
    };
    rows.push(Row {
        depth,
        kind: RowKind::Entry {
            path: node.entry.path.clone(),
            name: node.entry.name.clone(),
            is_dir: node.entry.is_dir,
            is_symlink: node.entry.is_symlink,
            expanded: node.expanded,
            loading: node.loading,
        },
    });
    if !node.entry.is_dir || !node.expanded {
        return;
    }
    let child_depth = depth + 1;
    if node.loading && node.children.is_none() {
        rows.push(Row {
            depth: child_depth,
            kind: RowKind::Message {
                text: "loading…".into(),
            },
        });
        return;
    }
    if let Some(error) = &node.error {
        rows.push(Row {
            depth: child_depth,
            kind: RowKind::Message {
                text: format!("could not load folder: {error}"),
            },
        });
    }
    if let Some(children) = &node.children {
        if children.is_empty() && !node.has_more && node.error.is_none() {
            rows.push(Row {
                depth: child_depth,
                kind: RowKind::Message {
                    text: "empty folder".into(),
                },
            });
        }
        for child in children {
            walk(nodes, child, child_depth, rows);
        }
        if node.has_more {
            rows.push(Row {
                depth: child_depth,
                kind: RowKind::LoadMore {
                    path: path.to_owned(),
                    loading: node.loading,
                },
            });
        }
    }
}

fn collect_reachable(nodes: &HashMap<String, EntryState>, roots: &[String]) -> HashSet<String> {
    let mut reachable = HashSet::new();
    let mut stack: Vec<String> = roots.to_vec();
    while let Some(path) = stack.pop() {
        if !reachable.insert(path.clone()) {
            continue;
        }
        if let Some(node) = nodes.get(&path) {
            if let Some(children) = &node.children {
                stack.extend(children.iter().cloned());
            }
        }
    }
    reachable
}

fn merge_entries(nodes: &mut HashMap<String, EntryState>, entries: Vec<TreeEntry>) -> Vec<String> {
    let mut children = Vec::with_capacity(entries.len());
    for entry in entries {
        let path = entry.path.clone();
        let mut state = nodes
            .remove(&path)
            .unwrap_or_else(|| EntryState::new(entry.clone()));
        if state.entry.is_dir != entry.is_dir {
            state = EntryState::new(entry.clone());
        } else {
            state.entry = entry;
        }
        nodes.insert(path.clone(), state);
        children.push(path);
    }
    children
}

#[derive(Clone, Copy)]
pub struct TreeStore {
    pub root: RwSignal<Option<String>>,
    pub nodes: RwSignal<HashMap<String, EntryState>>,
    pub root_children: RwSignal<Vec<String>>,
    pub root_loading: RwSignal<bool>,
    pub root_error: RwSignal<Option<String>>,
    pub show_hidden: RwSignal<bool>,
    pub rows: Memo<Vec<Row>>,
    generation: RwSignal<u64>,
}

impl TreeStore {
    pub fn new() -> Self {
        let root = RwSignal::new(None);
        let nodes = RwSignal::new(HashMap::new());
        let root_children = RwSignal::new(Vec::new());
        let root_loading = RwSignal::new(false);
        let root_error = RwSignal::new(None);
        let show_hidden = RwSignal::new(false);
        let rows = Memo::new(move |_| {
            let map = nodes.get();
            let roots = root_children.get();
            visible_rows(&map, &roots)
        });
        let generation = RwSignal::new(0_u64);
        Self {
            root,
            nodes,
            root_children,
            root_loading,
            root_error,
            show_hidden,
            rows,
            generation,
        }
    }

    pub fn reset_for(self, root: String) {
        self.generation.update(|value| *value += 1);
        self.root.set(Some(root));
        self.nodes.set(HashMap::new());
        self.root_children.set(Vec::new());
        self.root_error.set(None);
        self.root_loading.set(false);
    }

    pub fn clear(self) {
        self.generation.update(|value| *value += 1);
        self.root.set(None);
        self.nodes.set(HashMap::new());
        self.root_children.set(Vec::new());
        self.root_error.set(None);
        self.root_loading.set(false);
    }

    pub fn toggle_hidden(self) {
        self.show_hidden.update(|value| *value = !*value);
        self.generation.update(|value| *value += 1);
        self.nodes.set(HashMap::new());
        self.root_children.set(Vec::new());
        self.root_error.set(None);
        self.spawn_load_root();
    }

    pub fn spawn_load_root(self) {
        spawn_local(async move {
            self.load_root(true).await;
        });
    }

    pub fn toggle_dir(self, path: String) {
        let mut nodes = self.nodes.get_untracked();
        let Some(current) = nodes.get(&path) else {
            return;
        };
        if !current.entry.is_dir {
            return;
        }
        if current.expanded {
            if let Some(node) = nodes.get_mut(&path) {
                node.expanded = false;
            }
            self.nodes.set(nodes);
            return;
        }
        let needs_load = current.children.is_none() && !current.loading;
        if let Some(node) = nodes.get_mut(&path) {
            node.expanded = true;
            if needs_load {
                node.loading = true;
                node.error = None;
            }
        }
        self.nodes.set(nodes);
        if needs_load {
            spawn_local(async move {
                self.load_dir_children(path).await;
            });
        }
    }

    pub fn load_more(self, path: String) {
        spawn_local(async move {
            self.load_more_inner(path).await;
        });
    }

    pub fn refresh_dirs(self, dirs: Vec<String>) {
        let Some(root) = self.root.get_untracked() else {
            return;
        };
        for dir in dirs {
            if dir == root {
                spawn_local(async move {
                    self.load_root(false).await;
                });
            } else {
                let should_refresh = self.nodes.with_untracked(|nodes| {
                    nodes
                        .get(&dir)
                        .is_some_and(|node| node.entry.is_dir && node.expanded)
                });
                if should_refresh {
                    spawn_local(async move {
                        self.refresh_dir_children(dir).await;
                    });
                }
            }
        }
    }

    async fn load_root(self, show_spinner: bool) {
        let Some(root) = self.root.get_untracked() else {
            return;
        };
        let generation = self.generation.get_untracked();
        let show_hidden = self.show_hidden.get_untracked();
        if show_spinner {
            self.root_loading.set(true);
        }
        self.root_error.set(None);
        match tauri_api::list_dir(&root, show_hidden, 0, PAGE_SIZE).await {
            Ok(listing) => {
                if self.generation.get_untracked() != generation {
                    return;
                }
                let mut nodes = self.nodes.get_untracked();
                let roots = merge_entries(&mut nodes, listing.entries);
                let reachable = collect_reachable(&nodes, &roots);
                nodes.retain(|path, _| reachable.contains(path));
                self.nodes.set(nodes);
                self.root_children.set(roots);
                self.root_loading.set(false);
                self.root_error.set(None);
            }
            Err(error) => {
                if self.generation.get_untracked() != generation {
                    return;
                }
                self.root_loading.set(false);
                self.root_error.set(Some(error.message));
            }
        }
    }

    async fn load_dir_children(self, path: String) {
        if self.root.get_untracked().is_none() {
            return;
        }
        let generation = self.generation.get_untracked();
        let show_hidden = self.show_hidden.get_untracked();
        let result = tauri_api::list_dir(&path, show_hidden, 0, PAGE_SIZE).await;
        if self.generation.get_untracked() != generation {
            return;
        }
        let mut nodes = self.nodes.get_untracked();
        match result {
            Ok(listing) => {
                let children = merge_entries(&mut nodes, listing.entries);
                let Some(node) = nodes.get_mut(&path) else {
                    return;
                };
                node.children = Some(children);
                node.total = listing.total;
                node.has_more = listing.has_more;
                node.loading = false;
                node.error = None;
                let roots = self.root_children.get_untracked();
                let reachable = collect_reachable(&nodes, &roots);
                nodes.retain(|path, _| reachable.contains(path));
                self.nodes.set(nodes);
            }
            Err(error) => {
                if let Some(node) = nodes.get_mut(&path) {
                    node.loading = false;
                    node.error = Some(error.message);
                }
                self.nodes.set(nodes);
            }
        }
    }

    async fn refresh_dir_children(self, path: String) {
        let Some(root) = self.root.get_untracked() else {
            return;
        };
        let generation = self.generation.get_untracked();
        let show_hidden = self.show_hidden.get_untracked();
        let result = tauri_api::list_dir(&path, show_hidden, 0, PAGE_SIZE).await;
        if self.generation.get_untracked() != generation || self.root.get_untracked() != Some(root)
        {
            return;
        }
        let mut nodes = self.nodes.get_untracked();
        if !nodes
            .get(&path)
            .is_some_and(|node| node.entry.is_dir && node.expanded)
        {
            return;
        }
        match result {
            Ok(listing) => {
                let children = merge_entries(&mut nodes, listing.entries);
                if let Some(node) = nodes.get_mut(&path) {
                    node.children = Some(children);
                    node.total = listing.total;
                    node.has_more = listing.has_more;
                    node.loading = false;
                    node.error = None;
                }
                let roots = self.root_children.get_untracked();
                let reachable = collect_reachable(&nodes, &roots);
                nodes.retain(|path, _| reachable.contains(path));
                self.nodes.set(nodes);
            }
            Err(error) => {
                if let Some(node) = nodes.get_mut(&path) {
                    node.error = Some(error.message);
                }
                self.nodes.set(nodes);
            }
        }
    }

    async fn load_more_inner(self, path: String) {
        let Some(root) = self.root.get_untracked() else {
            return;
        };
        let generation = self.generation.get_untracked();
        let show_hidden = self.show_hidden.get_untracked();
        let (offset, already_loading) = self.nodes.with_untracked(|nodes| {
            nodes
                .get(&path)
                .map(|node| (node.children.as_ref().map_or(0, Vec::len), node.loading))
                .unwrap_or((0, true))
        });
        if already_loading {
            return;
        }
        {
            let mut nodes = self.nodes.get_untracked();
            if let Some(node) = nodes.get_mut(&path) {
                node.loading = true;
            }
            self.nodes.set(nodes);
        }
        let result = tauri_api::list_dir(&path, show_hidden, offset, PAGE_SIZE).await;
        if self.generation.get_untracked() != generation || self.root.get_untracked() != Some(root)
        {
            return;
        }
        let mut nodes = self.nodes.get_untracked();
        match result {
            Ok(listing) => {
                let mut added = merge_entries(&mut nodes, listing.entries);
                if let Some(node) = nodes.get_mut(&path) {
                    if let Some(children) = &mut node.children {
                        children.append(&mut added);
                    } else {
                        node.children = Some(added);
                    }
                    node.total = listing.total;
                    node.has_more = listing.has_more;
                    node.loading = false;
                    node.error = None;
                }
                self.nodes.set(nodes);
            }
            Err(error) => {
                if let Some(node) = nodes.get_mut(&path) {
                    node.loading = false;
                    node.error = Some(error.message);
                }
                self.nodes.set(nodes);
            }
        }
    }
}

impl Default for TreeStore {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, path: &str, is_dir: bool) -> TreeEntry {
        TreeEntry {
            name: name.into(),
            path: path.into(),
            is_dir,
            is_symlink: false,
        }
    }

    #[test]
    fn flattens_expanded_folders_and_hides_collapsed_children() {
        let mut nodes = HashMap::new();
        nodes.insert(
            "/root/src".into(),
            EntryState {
                entry: entry("src", "/root/src", true),
                expanded: true,
                loading: false,
                error: None,
                children: Some(vec!["/root/src/main.rs".into()]),
                total: 1,
                has_more: false,
            },
        );
        nodes.insert(
            "/root/src/main.rs".into(),
            EntryState::new(entry("main.rs", "/root/src/main.rs", false)),
        );
        nodes.insert(
            "/root/docs".into(),
            EntryState::new(entry("docs", "/root/docs", true)),
        );
        let rows = visible_rows(&nodes, &["/root/src".into(), "/root/docs".into()]);
        let texts: Vec<String> = rows
            .iter()
            .map(|row| match &row.kind {
                RowKind::Entry { name, .. } => format!("{}{name}", "  ".repeat(row.depth)),
                RowKind::Message { text } => text.clone(),
                RowKind::LoadMore { .. } => "more".into(),
            })
            .collect();
        assert_eq!(texts, vec!["src", "  main.rs", "docs"]);
    }

    #[test]
    fn renders_loading_empty_error_and_load_more_placeholders() {
        let mut nodes = HashMap::new();
        nodes.insert(
            "/root/loading".into(),
            EntryState {
                entry: entry("loading", "/root/loading", true),
                expanded: true,
                loading: true,
                error: None,
                children: None,
                total: 0,
                has_more: false,
            },
        );
        nodes.insert(
            "/root/empty".into(),
            EntryState {
                entry: entry("empty", "/root/empty", true),
                expanded: true,
                loading: false,
                error: None,
                children: Some(vec![]),
                total: 0,
                has_more: false,
            },
        );
        nodes.insert(
            "/root/error".into(),
            EntryState {
                entry: entry("error", "/root/error", true),
                expanded: true,
                loading: false,
                error: Some("permission denied".into()),
                children: None,
                total: 0,
                has_more: false,
            },
        );
        nodes.insert(
            "/root/big".into(),
            EntryState {
                entry: entry("big", "/root/big", true),
                expanded: true,
                loading: false,
                error: None,
                children: Some(vec![]),
                total: 900,
                has_more: true,
            },
        );
        let roots: Vec<String> = ["loading", "empty", "error", "big"]
            .iter()
            .map(|name| format!("/root/{name}"))
            .collect();
        let rows = visible_rows(&nodes, &roots);
        let messages: Vec<&str> = rows
            .iter()
            .filter_map(|row| match &row.kind {
                RowKind::Message { text } => Some(text.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(
            messages,
            vec![
                "loading…",
                "empty folder",
                "could not load folder: permission denied"
            ]
        );
        assert!(rows
            .iter()
            .any(|row| matches!(&row.kind, RowKind::LoadMore { path, .. } if path == "/root/big")));
    }
}
