use leptos::prelude::*;
use wasm_bindgen_futures::spawn_local;

use crate::store::AppStore;
use crate::tauri_api;

use super::icons::FileIcon;

const DISPLAY_LIMIT: usize = 100;

#[derive(Clone, Debug, PartialEq, Eq)]
struct RankedFile {
    path: String,
    relative: String,
    name: String,
    directory: String,
    score: i32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct RankedFiles {
    items: Vec<RankedFile>,
    total: usize,
}

fn relative_path<'a>(path: &'a str, root: &str) -> &'a str {
    path.strip_prefix(root)
        .unwrap_or(path)
        .trim_start_matches(['/', '\\'])
}

/// Case-insensitive subsequence matching with bonuses for readable, local matches.
fn fuzzy_score(path: &str, query: &str) -> Option<i32> {
    let query = query.trim();
    if query.is_empty() {
        return Some(0);
    }

    let path_lower = path.to_lowercase();
    let query_lower = query.to_lowercase();
    let path_chars: Vec<char> = path_lower.chars().collect();
    let query_chars: Vec<char> = query_lower.chars().collect();
    let filename_start = path_chars
        .iter()
        .rposition(|character| matches!(character, '/' | '\\'))
        .map_or(0, |index| index + 1);

    let mut positions = Vec::with_capacity(query_chars.len());
    let mut query_index = 0;
    for (path_index, character) in path_chars.iter().enumerate() {
        if query_chars.get(query_index) == Some(character) {
            positions.push(path_index);
            query_index += 1;
            if query_index == query_chars.len() {
                break;
            }
        }
    }
    if query_index != query_chars.len() {
        return None;
    }

    let mut score = 100_i32;
    let mut previous = None;
    let mut gap = 0_usize;
    for position in &positions {
        score += 4;
        if *position >= filename_start {
            score += 10;
        }
        if *position == 0 || matches!(path_chars[*position - 1], '/' | '\\') {
            score += 8;
        }
        if previous == position.checked_sub(1) {
            score += 7;
        } else if let Some(previous) = previous {
            gap += position.saturating_sub(previous + 1);
        }
        previous = Some(*position);
    }

    let filename = path_lower
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(path_lower.as_str());
    if filename == query_lower {
        score += 240;
    } else if filename.starts_with(&query_lower) {
        score += 150;
    } else if filename.contains(&query_lower) {
        score += 110;
    }
    if path_lower.contains(&query_lower) {
        score += 45;
    }

    let length_penalty = (path_chars.len() / 16) as i32;
    let start_penalty = (positions.first().copied().unwrap_or_default() / 4) as i32;
    let gap_penalty = (gap / 2) as i32;
    Some(score - length_penalty - start_penalty - gap_penalty)
}

fn rank_files(files: &[String], root: &str, query: &str) -> RankedFiles {
    let mut items: Vec<RankedFile> = files
        .iter()
        .filter_map(|path| {
            let relative = relative_path(path, root).replace('\\', "/");
            let score = fuzzy_score(&relative, query)?;
            let name = relative
                .rsplit('/')
                .next()
                .unwrap_or(relative.as_str())
                .to_owned();
            let directory = relative
                .rsplit_once('/')
                .map(|(directory, _)| directory.to_owned())
                .unwrap_or_default();
            Some(RankedFile {
                path: path.clone(),
                relative,
                name,
                directory,
                score,
            })
        })
        .collect();

    items.sort_by(|left, right| {
        right
            .score
            .cmp(&left.score)
            .then_with(|| {
                left.relative
                    .to_lowercase()
                    .cmp(&right.relative.to_lowercase())
            })
            .then_with(|| left.relative.cmp(&right.relative))
    });
    let total = items.len();
    items.truncate(DISPLAY_LIMIT);
    RankedFiles { items, total }
}

/// Telescope-style file finder. The parent owns visibility; the finder owns search state.
#[component]
pub fn FileFinder(open: RwSignal<bool>) -> impl IntoView {
    let store = expect_context::<AppStore>();
    let input_ref = NodeRef::<leptos::html::Input>::new();
    let query = RwSignal::new(String::new());
    let files = RwSignal::new(Vec::<String>::new());
    let selected = RwSignal::new(0_usize);
    let loading = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);
    let index_truncated = RwSignal::new(false);
    let scanned = RwSignal::new(0_usize);
    let loaded_root = RwSignal::new(None::<String>);
    let request_sequence = RwSignal::new(0_u64);

    let ranked = Memo::new(move |_| {
        let root = store
            .folder
            .with(|folder| folder.as_ref().map(|folder| folder.root.clone()))
            .unwrap_or_default();
        rank_files(&files.get(), &root, &query.get())
    });

    Effect::new(move |_| {
        let is_open = open.get();
        let root = store.folder.get().map(|folder| folder.root);
        let request_id = request_sequence.get_untracked().wrapping_add(1);
        request_sequence.set(request_id);

        if !is_open {
            loading.set(false);
            return;
        }

        query.set(String::new());
        selected.set(0);
        if let Some(input) = input_ref.get() {
            let _ = input.focus();
            input.select();
        }

        let Some(root) = root else {
            loaded_root.set(None);
            files.set(Vec::new());
            loading.set(false);
            error.set(None);
            index_truncated.set(false);
            scanned.set(0);
            return;
        };

        // A folder's index is fetched lazily once, then reused on later opens.
        if loaded_root.get_untracked().as_deref() == Some(root.as_str()) {
            loading.set(false);
            error.set(None);
            return;
        }

        loaded_root.set(None);
        files.set(Vec::new());
        selected.set(0);
        loading.set(true);
        error.set(None);
        index_truncated.set(false);
        scanned.set(0);
        spawn_local(async move {
            let response = tauri_api::list_workspace_files().await;
            // A close, reopen, or folder switch invalidates older requests.
            if request_sequence.get_untracked() != request_id {
                return;
            }
            loading.set(false);
            match response {
                Ok(result) => {
                    loaded_root.set(Some(root));
                    files.set(result.files);
                    index_truncated.set(result.truncated);
                    scanned.set(result.scanned);
                    selected.set(0);
                }
                Err(api_error) => {
                    files.set(Vec::new());
                    error.set(Some(api_error.message));
                }
            }
        });
    });

    let open_path = move |path: String| {
        store.open_file(path);
        open.set(false);
    };
    let accept_selected = move || {
        let ranked = ranked.get_untracked();
        if ranked.items.is_empty() {
            return;
        }
        let index = selected.get_untracked().min(ranked.items.len() - 1);
        open_path(ranked.items[index].path.clone());
    };
    let move_selection = move |delta: isize| {
        let len = ranked.with_untracked(|ranked| ranked.items.len());
        if len == 0 {
            return;
        }
        let current = selected.get_untracked().min(len - 1) as isize;
        let len = len as isize;
        selected.set((((current + delta) % len + len) % len) as usize);
    };

    view! {
        <Show when=move || open.get()>
            <div class="palette-overlay file-finder-overlay">
                <button
                    type="button"
                    class="palette-backdrop"
                    aria-label="close file finder"
                    on:click=move |_| open.set(false)
                ></button>
                <div
                    class="palette-dialog file-finder-dialog"
                    role="dialog"
                    aria-modal="true"
                    aria-label="Find files"
                >
                    <input
                        node_ref=input_ref
                        class="palette-input file-finder-input"
                        type="text"
                        role="combobox"
                        aria-expanded="true"
                        aria-controls="file-finder-list"
                        aria-autocomplete="list"
                        aria-activedescendant=move || {
                            let len = ranked.with(|ranked| ranked.items.len());
                            (len > 0).then(|| {
                                let index = selected.get().min(len - 1);
                                format!("file-finder-option-{index}")
                            })
                        }
                        aria-label="Search files by path"
                        placeholder="Search files by name or path…"
                        autocomplete="off"
                        autocapitalize="off"
                        spellcheck="false"
                        prop:value=move || query.get()
                        on:input=move |event| {
                            query.set(event_target_value(&event));
                            selected.set(0);
                        }
                        on:keydown=move |event: web_sys::KeyboardEvent| match event.key().as_str() {
                            "ArrowDown" => {
                                event.prevent_default();
                                move_selection(1);
                            }
                            "ArrowUp" => {
                                event.prevent_default();
                                move_selection(-1);
                            }
                            "Enter" => {
                                event.prevent_default();
                                event.stop_propagation();
                                accept_selected();
                            }
                            "Escape" => {
                                event.prevent_default();
                                event.stop_propagation();
                                open.set(false);
                            }
                            _ => {}
                        }
                    />
                    <div
                        class="palette-list file-finder-list"
                        id="file-finder-list"
                        role="listbox"
                        aria-label="Workspace files"
                        aria-busy=move || if loading.get() { "true" } else { "false" }
                    >
                        {move || {
                            if loading.get() {
                                return view! {
                                    <div class="palette-empty file-finder-state" role="status">
                                        "Indexing files…"
                                    </div>
                                }
                                .into_any();
                            }
                            if let Some(message) = error.get() {
                                return view! {
                                    <div class="palette-empty file-finder-state error" role="alert">
                                        {format!("Could not index files: {message}")}
                                    </div>
                                }
                                .into_any();
                            }

                            let current = ranked.get();
                            if current.items.is_empty() {
                                let message = if store.folder.get().is_none() {
                                    "Open a folder to find files.".to_owned()
                                } else if files.with(Vec::is_empty) {
                                    "No files found in this folder.".to_owned()
                                } else {
                                    "No matching files".to_owned()
                                };
                                return view! {
                                    <div class="palette-empty file-finder-state" role="status">
                                        {message}
                                    </div>
                                }
                                .into_any();
                            }

                            let current_index = selected.get().min(current.items.len() - 1);
                            current
                                .items
                                .into_iter()
                                .enumerate()
                                .map(|(index, file)| {
                                    let click_path = file.path.clone();
                                    let title = file.path.clone();
                                    let icon_name = file.name.clone();
                                    view! {
                                        <button
                                            type="button"
                                            id=format!("file-finder-option-{index}")
                                            class="palette-item file-finder-item"
                                            class:selected=index == current_index
                                            role="option"
                                            aria-selected=if index == current_index { "true" } else { "false" }
                                            title=title
                                            on:mouseenter=move |_| selected.set(index)
                                            on:click=move |_| open_path(click_path.clone())
                                        >
                                            <FileIcon name=icon_name />
                                            <span class="file-finder-name">{file.name}</span>
                                            <span class="file-finder-path">{file.directory}</span>
                                        </button>
                                    }
                                })
                                .collect_view()
                                .into_any()
                        }}
                    </div>
                    {move || {
                        let total = ranked.with(|ranked| ranked.total);
                        let shown = ranked.with(|ranked| ranked.items.len());
                        let truncated = index_truncated.get();
                        if shown == 0 || (total <= shown && !truncated) {
                            return None;
                        }
                        let mut notes = Vec::new();
                        if total > shown {
                            notes.push(format!("Showing {shown} of {total} matching files"));
                        }
                        if truncated {
                            notes.push(format!(
                                "Index truncated after {} entries; results may be incomplete",
                                scanned.get()
                            ));
                        }
                        Some(view! {
                            <div class="palette-empty file-finder-footer" role="status">
                                {notes.join(" · ")}
                            </div>
                        })
                    }}
                </div>
            </div>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fuzzy_matching_is_case_insensitive_and_requires_a_subsequence() {
        assert!(fuzzy_score("src/MainPanel.rs", "mainpanel").is_some());
        assert!(fuzzy_score("src/main.rs", "mrs").is_some());
        assert_eq!(fuzzy_score("src/main.rs", "xyz"), None);
        assert_eq!(fuzzy_score("src/main.rs", ""), Some(0));
    }

    #[test]
    fn fuzzy_matching_prefers_contiguous_filename_matches() {
        let contiguous = fuzzy_score("src/main.rs", "main").expect("contiguous match");
        let scattered = fuzzy_score("src/m-a-i-n.rs", "main").expect("scattered match");
        assert!(contiguous > scattered);

        let in_filename = fuzzy_score("src/main.rs", "main").expect("filename match");
        let in_directory = fuzzy_score("main/mod.rs", "main").expect("directory match");
        assert!(in_filename > in_directory);
    }

    #[test]
    fn fuzzy_matching_rewards_path_segment_boundaries() {
        let boundaries = fuzzy_score("src/main.rs", "sm").expect("boundary match");
        let interior = fuzzy_score("asylum.rs", "sm").expect("interior match");
        assert!(boundaries > interior);
    }

    #[test]
    fn ranking_uses_relative_paths_and_caps_displayed_results() {
        let root = "/workspace";
        let files = vec![
            "/workspace/src/main.rs".to_owned(),
            "/workspace/main/mod.rs".to_owned(),
            "/workspace/README.md".to_owned(),
        ];
        let ranked = rank_files(&files, root, "main");
        assert_eq!(ranked.total, 2);
        assert_eq!(ranked.items[0].relative, "src/main.rs");

        let many: Vec<String> = (0..125)
            .map(|index| format!("/workspace/file-{index:03}.txt"))
            .collect();
        let ranked = rank_files(&many, root, "file");
        assert_eq!(ranked.total, 125);
        assert_eq!(ranked.items.len(), DISPLAY_LIMIT);
    }
}
