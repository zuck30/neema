use leptos::prelude::*;
use wasm_bindgen::JsCast;

use crate::bridge;
use crate::diagnostics::DiagnosticSeverity;
use crate::layout::{LayoutState, RegionId};
use crate::markdown;
use crate::store::{
    find_matches, smart_case, utf16_offset, AppStore, AssetKind, EditorTab, FindState,
};
use crate::syntax::{Language, Token};

use super::icons::{
    ChevronDown, ChevronRight, ChevronUp, CloseIcon, ErrorIcon, FileIcon, SaveIcon,
};
use super::region_header::RegionHeader;

#[component]
pub fn EditorPane() -> impl IntoView {
    let store = expect_context::<AppStore>();
    let _layout = expect_context::<LayoutState>();
    let editor = store.editor;

    let is_empty = Memo::new(move |_| editor.tabs.with(Vec::is_empty));
    let is_loading = Memo::new(move |_| {
        editor
            .active_tab
            .with(|tab| tab.as_ref().is_some_and(|tab| tab.loading))
    });
    let show_editor = Memo::new(move |_| {
        editor.active_tab.with(|tab| {
            tab.as_ref().is_some_and(|tab| {
                tab.asset_kind.is_none()
                    && !tab.loading
                    && tab.error.is_none()
                    && !(tab.preview && markdown::is_markdown_path(&tab.path))
            })
        })
    });
    let show_preview = Memo::new(move |_| {
        editor.active_tab.with(|tab| {
            tab.as_ref().is_some_and(|tab| {
                tab.preview
                    && !tab.loading
                    && tab.error.is_none()
                    && markdown::is_markdown_path(&tab.path)
            })
        })
    });

    view! {
        <section class="editor-pane">
            {move || {
                (!is_empty.get()).then(|| {
                    view! {
                        <div class="tabs-bar">
                            <RegionHeader region=RegionId::Editor label="Editor" class="editor-grip" />
                            <div class="tabs-scroll" role="tablist">
                                {move || {
                                    editor
                                        .tabs
                                        .get()
                                        .into_iter()
                                        .map(|tab| render_tab(store, tab))
                                        .collect_view()
                                }}
                            </div>
                            <div class="tabs-actions">
                                {move || {
                                    let tab = editor.active_tab.get()?;
                                    markdown::is_markdown_path(&tab.path).then(|| {
                                        let preview = tab.preview;
                                        view! {
                                            <button
                                                class="btn-ghost small preview-btn"
                                                class:active=preview
                                                disabled=tab.loading || tab.error.is_some()
                                                on:click=move |_| store.toggle_preview()
                                                title="Toggle markdown preview (⌘⇧V)"
                                            >
                                                {if preview { "Code" } else { "Preview" }}
                                            </button>
                                        }
                                    })
                                }}
                                {move || {
                                    let tab = editor.active_tab.get()?;
                                    (tab.dirty || tab.saving).then(|| {
                                        view! {
                                            <button
                                                class="btn-ghost small save-btn"
                                                disabled=tab.saving || tab.loading
                                                on:click=move |_| store.save_file()
                                                title="Save (⌘S)"
                                            >
                                                <SaveIcon />
                                                <span>{if tab.saving { "Saving…" } else { "Save" }}</span>
                                            </button>
                                        }
                                    })
                                }}
                            </div>
                        </div>
                    }
                })
            }}

            {move || render_breadcrumbs(store)}

            <div class="editor-body">
                {move || is_empty.get().then(|| view! { <EmptyEditor /> })}

                {move || {
                    is_loading
                        .get()
                        .then(|| view! { <div class="editor-state">"Opening…"</div> })
                }}

                {move || {
                    editor.active_tab.with(|tab| {
                        let tab = tab.as_ref()?;
                        let error = tab.error.clone()?;
                        Some(
                            view! {
                                <div class="editor-state error">
                                    <ErrorIcon />
                                    <p class="editor-state-title">{tab.name.clone()}</p>
                                    <p class="editor-state-detail">{error}</p>
                                </div>
                            }
                            .into_any(),
                        )
                    })
                }}

                {move || {
                    editor.active_tab.with(|tab| {
                        let tab = tab.as_ref()?;
                        let kind = tab.asset_kind?;
                        Some(
                            view! { <AssetPreview kind=kind path=tab.path.clone() /> }
                                .into_any(),
                        )
                    })
                }}

                {move || {
                    show_preview
                        .get()
                        .then(|| view! { <MarkdownPreview /> })
                }}

                {move || {
                    show_editor
                        .get()
                        .then(|| view! { <EditorCode /> })
                }}
            </div>
        </section>
    }
}

fn tab_diagnostic_counts(store: AppStore, path: &str) -> Option<(usize, usize, String)> {
    store.diagnostics.with(|map| {
        let diagnostics = map.get(path)?;
        let errors = diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.severity == DiagnosticSeverity::Error)
            .count();
        let warnings = diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.severity == DiagnosticSeverity::Warning)
            .count();
        if errors == 0 && warnings == 0 {
            return None;
        }
        let first = diagnostics
            .first()
            .map(|diagnostic| diagnostic.message.clone())
            .unwrap_or_default();
        Some((errors, warnings, first))
    })
}

fn render_tab(store: AppStore, tab: EditorTab) -> AnyView {
    let click_path = tab.path.clone();
    let close_path = tab.path.clone();
    let active_path = tab.path.clone();
    let title = tab.path.clone();
    let name = tab.name.clone();
    let icon_name = tab.name.clone();
    let dirty = tab.dirty;
    let name_class_path = tab.path.clone();
    let badge_path = tab.path.clone();
    view! {
        <div
            class="tab"
            class:active=move || store.editor.active_path.get().as_deref() == Some(active_path.as_str())
            class:dirty=dirty
            role="tab"
            title=title
            on:click=move |_| store.activate_tab(click_path.clone())
        >
            <FileIcon name=icon_name />
            <span
                class=move || {
                    match tab_diagnostic_counts(store, &name_class_path) {
                        Some((errors, _, _)) if errors > 0 => "tab-name has-error",
                        Some(_) => "tab-name has-warning",
                        None => "tab-name",
                    }
                }
            >
                {name.clone()}
            </span>
            {move || {
                let (errors, warnings, first) = tab_diagnostic_counts(store, &badge_path)?;
                let (class, count, label) = if errors > 0 {
                    (
                        "tab-diag-badge has-error",
                        errors,
                        if errors == 1 { "error" } else { "errors" },
                    )
                } else {
                    (
                        "tab-diag-badge has-warning",
                        warnings,
                        if warnings == 1 { "warning" } else { "warnings" },
                    )
                };
                Some(
                    view! {
                        <span class=class title=format!("{count} {label}: {first}")>
                            {count}
                        </span>
                    },
                )
            }}
            <button
                class="tab-close"
                title=if dirty { "Unsaved changes — close tab" } else { "Close tab" }
                on:click=move |event| {
                    event.stop_propagation();
                    store.close_tab(close_path.clone());
                }
            >
                {if dirty {
                    view! { <span class="tab-dirty-dot"></span> }.into_any()
                } else {
                    view! { <CloseIcon /> }.into_any()
                }}
            </button>
        </div>
    }
    .into_any()
}

fn render_breadcrumbs(store: AppStore) -> Option<AnyView> {
    let tab = store.editor.active_tab.get()?;
    let root = store
        .folder
        .get_untracked()
        .map(|folder| folder.root)
        .unwrap_or_default();
    let relative = tab
        .path
        .strip_prefix(&root)
        .unwrap_or(tab.path.as_str())
        .trim_start_matches('/');
    let parts: Vec<String> = if relative.is_empty() {
        vec![tab.name.clone()]
    } else {
        relative
            .split('/')
            .filter(|part| !part.is_empty())
            .map(str::to_owned)
            .collect()
    };
    let last_index = parts.len().saturating_sub(1);
    let file_name = tab.name.clone();
    Some(
        view! {
            <div class="breadcrumbs" aria-label="breadcrumb">
                <div class="breadcrumb-items">
                    {parts
                        .into_iter()
                        .enumerate()
                        .map(|(index, part)| {
                            let is_last = index == last_index;
                            let icon_name = file_name.clone();
                            view! {
                                <span class="breadcrumb-item" class:last=is_last>
                                    {(index > 0)
                                        .then(|| view! { <span class="breadcrumb-sep"><ChevronRight /></span> })}
                                    {is_last.then(|| view! { <FileIcon name=icon_name /> })}
                                    <span>{part}</span>
                                </span>
                            }
                        })
                        .collect_view()}
                </div>
            </div>
        }
        .into_any(),
    )
}

#[component]
fn AssetPreview(kind: AssetKind, path: String) -> impl IntoView {
    let url = bridge::asset_url(&path);
    let name = path.rsplit('/').next().unwrap_or(path.as_str()).to_owned();
    match kind {
        AssetKind::Image => view! {
            <div class="asset-preview image">
                <img class="asset-media" src=url alt=name />
            </div>
        }
        .into_any(),
        AssetKind::Video => view! {
            <div class="asset-preview video">
                <video class="asset-media" src=url controls=true preload="metadata"></video>
            </div>
        }
        .into_any(),
        AssetKind::Audio => view! {
            <div class="asset-preview audio">
                <div class="audio-card">
                    <div class="audio-name">{name}</div>
                    <audio class="asset-media" src=url controls=true preload="metadata"></audio>
                </div>
            </div>
        }
        .into_any(),
    }
}

#[component]
fn MarkdownPreview() -> impl IntoView {
    let store = expect_context::<AppStore>();
    let html = Memo::new(move |_| {
        store.editor.active_tab.with(|tab| {
            let Some(tab) = tab.as_ref() else {
                return String::new();
            };
            let path = tab.path.clone();
            markdown::render(&tab.content, &mut |source| {
                markdown_image_url(&path, source)
            })
        })
    });
    view! {
        <div
            class="markdown-preview"
            tabindex="0"
            aria-label="markdown preview"
            inner_html=move || html.get()
        ></div>
    }
}

/// Turn an image source in a README into a URL the asset protocol can serve.
fn markdown_image_url(markdown_path: &str, source: &str) -> String {
    let source = source.trim();
    if source.is_empty()
        || source.starts_with("http://")
        || source.starts_with("https://")
        || source.starts_with("data:")
        || source.starts_with("//")
    {
        return source.to_owned();
    }
    let directory = markdown_path
        .rsplit_once('/')
        .map(|(directory, _)| directory)
        .unwrap_or("");
    let joined = if directory.is_empty() {
        source.to_owned()
    } else {
        format!("{directory}/{source}")
    };
    bridge::asset_url(&normalize_asset_path(&joined))
}

/// Resolve `.` and `..` segments so the asset path stays canonical.
fn normalize_asset_path(path: &str) -> String {
    let absolute = path.starts_with('/');
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    let joined = parts.join("/");
    if absolute {
        format!("/{joined}")
    } else {
        joined
    }
}

#[component]
fn EmptyEditor() -> impl IntoView {
    view! {
        <div class="editor-empty">
            <img class="editor-empty-logo" src="/app-icon.png" alt="" />
            <div class="editor-empty-title">"neema"</div>
            <div class="editor-empty-hint">"Select a file in the Explorer to start editing."</div>
            <div class="editor-empty-keys">
                <span><kbd>"⌘O"</kbd>" open folder"</span>
                <span><kbd>"⌘S"</kbd>" save file"</span>
                <span><kbd>"⌘F"</kbd>" find in file"</span>
                <span><kbd>"⌘B"</kbd>" toggle explorer"</span>
                <span><kbd>"⌘`"</kbd>" focus terminal"</span>
            </div>
        </div>
    }
}

#[component]
fn EditorCode() -> impl IntoView {
    let store = expect_context::<AppStore>();
    let editor = store.editor;
    let find = editor.find;
    let scroll_top = RwSignal::new(0.0_f64);
    let scroll_left = RwSignal::new(0.0_f64);
    let textarea_ref = NodeRef::<leptos::html::Textarea>::new();

    let tokens = Memo::new(move |_| {
        editor.active_tab.with(|tab| {
            tab.as_ref()
                .map(|tab| Language::from_path(&tab.path).highlight(&tab.content))
                .unwrap_or_default()
        })
    });

    let line_numbers = Memo::new(move |_| {
        let lines = editor.active_tab.with(|tab| {
            tab.as_ref()
                .map(|tab| tab.content.split('\n').count().max(1))
                .unwrap_or(1)
        });
        (1..=lines)
            .map(|line| line.to_string())
            .collect::<Vec<_>>()
            .join("\n")
    });

    let content_value = move || {
        editor.active_tab.with(|tab| {
            tab.as_ref()
                .map(|tab| tab.content.clone())
                .unwrap_or_default()
        })
    };

    let match_ranges = Memo::new(move |_| {
        if !find.open.get() {
            return Vec::new();
        }
        let query = find.query.get();
        if query.is_empty() {
            return Vec::new();
        }
        let match_case = smart_case(&query);
        editor.active_tab.with(|tab| {
            tab.as_ref()
                .map(|tab| find_matches(&tab.content, &query, match_case))
                .unwrap_or_default()
        })
    });

    let current_match = Memo::new(move |_| {
        let matches = match_ranges.get();
        if matches.is_empty() {
            return None;
        }
        let index = find.index.get() % matches.len();
        matches.get(index).copied()
    });

    let current_line_style = move || {
        let line = f64::from(editor.cursor_line.get().max(1));
        let top = 12.0 + (line - 1.0) * 20.0 - scroll_top.get();
        format!("transform: translateY({top}px)")
    };

    Effect::new(move |_| {
        let _ = editor.active_path.get();
        scroll_top.set(0.0);
        scroll_left.set(0.0);
        if let Some(area) = textarea_ref.get() {
            area.set_scroll_top(0);
            area.set_scroll_left(0);
        }
    });

    // Select the focused match in the textarea and scroll it into view. This
    // runs only on explicit find actions so typing in the editor is not
    // interrupted by the selection jumping around.
    Effect::new(move |_| {
        let _ = find.open.get();
        let _ = find.query.get();
        let _ = find.index.get();
        let _ = find.reveal.get();
        let _ = editor.active_path.get();
        if !find.open.get_untracked() {
            return;
        }
        let Some((start, end)) = current_match.get_untracked() else {
            return;
        };
        let Some(area) = textarea_ref.get() else {
            return;
        };
        let content = editor.active_tab.with_untracked(|tab| {
            tab.as_ref()
                .map(|tab| tab.content.clone())
                .unwrap_or_default()
        });
        let _ =
            area.set_selection_range(utf16_offset(&content, start), utf16_offset(&content, end));
        let line = content
            .get(..start)
            .map(|prefix| prefix.matches('\n').count())
            .unwrap_or(0);
        let viewport = f64::from(area.client_height());
        let max_top = f64::from(area.scroll_height() - area.client_height()).max(0.0);
        let target = (line as f64 * 20.0 - viewport / 2.0).clamp(0.0, max_top);
        area.set_scroll_top(target as i32);
        area.set_scroll_left(0);
        scroll_top.set(target);
        scroll_left.set(0.0);
    });

    // Jump to a match clicked in the search panel once its file has loaded.
    Effect::new(move |_| {
        let Some(target) = store.pending_reveal.get() else {
            return;
        };
        let Some(tab) = editor.active_tab.get() else {
            return;
        };
        if tab.path != target.path || tab.loading || tab.error.is_some() {
            return;
        }
        let Some(area) = textarea_ref.get() else {
            return;
        };
        let content = tab.content;
        let start = clamp_boundary(&content, target.start);
        let end = clamp_boundary(&content, target.end).max(start);
        let _ =
            area.set_selection_range(utf16_offset(&content, start), utf16_offset(&content, end));
        let line = content
            .get(..start)
            .map(|prefix| prefix.matches('\n').count())
            .unwrap_or(0);
        let viewport = f64::from(area.client_height());
        let max_top = f64::from(area.scroll_height() - area.client_height()).max(0.0);
        let target_top = (line as f64 * 20.0 - viewport / 2.0).clamp(0.0, max_top);
        area.set_scroll_top(target_top as i32);
        area.set_scroll_left(0);
        scroll_top.set(target_top);
        scroll_left.set(0.0);
        store.pending_reveal.set(None);
        let _ = area.focus();
    });

    let on_scroll = move |event: web_sys::Event| {
        if let Some(target) = event
            .target()
            .and_then(|target| target.dyn_into::<web_sys::HtmlTextAreaElement>().ok())
        {
            scroll_top.set(f64::from(target.scroll_top()));
            scroll_left.set(f64::from(target.scroll_left()));
        }
    };

    let refresh_cursor = move || {
        if let Some(area) = textarea_ref.get() {
            update_cursor(store, &area);
        }
    };

    view! {
        <div class="editor-surface">
            <div class="line-gutter" aria-hidden="true">
                <pre style=move || format!("transform: translateY(-{}px)", scroll_top.get())>
                    {move || line_numbers.get()}
                </pre>
            </div>
            <div class="editor-code">
                <div class="current-line" style=current_line_style></div>
                <pre
                    class="syntax-layer"
                    aria-hidden="true"
                    style=move || format!("transform: translate({}px, {}px)", -scroll_left.get(), -scroll_top.get())
                >
                    {move || render_tokens(tokens.get(), &match_ranges.get(), current_match.get())}
                </pre>
                <textarea
                    node_ref=textarea_ref
                    class="editor-textarea"
                    prop:value=content_value
                    wrap="off"
                    spellcheck="false"
                    autocomplete="off"
                    autocapitalize="off"
                    aria-label="file contents"
                    on:input=move |event| {
                        if let Some(area) = event
                            .target()
                            .and_then(|target| target.dyn_into::<web_sys::HtmlTextAreaElement>().ok())
                        {
                            store.set_editor_content(area.value());
                            update_cursor(store, &area);
                        }
                    }
                    on:scroll=on_scroll
                    on:keyup=move |_| refresh_cursor()
                    on:click=move |_| refresh_cursor()
                ></textarea>
            </div>
            <FindWidget textarea_ref=textarea_ref />
        </div>
    }
}

/// Render syntax tokens, wrapping find matches so they show through the
/// transparent textarea above.
fn render_tokens(
    tokens: Vec<Token>,
    matches: &[(usize, usize)],
    current: Option<(usize, usize)>,
) -> AnyView {
    let mut views: Vec<AnyView> = Vec::new();
    let mut position = 0;
    for token in tokens {
        let token_start = position;
        let token_end = position + token.text.len();
        position = token_end;
        let mut cursor = token_start;
        // Matches are sorted and never overlap, so skip everything that ends
        // before this token and stop at the first match starting after it.
        let first = matches.partition_point(|&(_, end)| end <= token_start);
        for &(match_start, match_end) in &matches[first..] {
            if match_start >= token_end {
                break;
            }
            let start = match_start.max(token_start);
            let end = match_end.min(token_end);
            if start > cursor {
                push_token_span(
                    &mut views,
                    token.class,
                    &token.text[cursor - token_start..start - token_start],
                );
            }
            push_match_mark(
                &mut views,
                &token.text[start - token_start..end - token_start],
                current == Some((match_start, match_end)),
            );
            cursor = end;
        }
        if cursor < token_end {
            push_token_span(&mut views, token.class, &token.text[cursor - token_start..]);
        }
    }
    views.collect_view().into_any()
}

fn push_token_span(views: &mut Vec<AnyView>, class: &'static str, text: &str) {
    if text.is_empty() {
        return;
    }
    let text = text.to_owned();
    if class.is_empty() {
        views.push(view! { <span>{text}</span> }.into_any());
    } else {
        views.push(view! { <span class=class>{text}</span> }.into_any());
    }
}

fn push_match_mark(views: &mut Vec<AnyView>, text: &str, current: bool) {
    if text.is_empty() {
        return;
    }
    let text = text.to_owned();
    let class = if current {
        "find-hit current"
    } else {
        "find-hit"
    };
    views.push(view! { <mark class=class>{text}</mark> }.into_any());
}

#[component]
fn FindWidget(textarea_ref: NodeRef<leptos::html::Textarea>) -> impl IntoView {
    let store = expect_context::<AppStore>();
    let find: FindState = store.editor.find;
    let find_input_ref = NodeRef::<leptos::html::Input>::new();
    let replace_input_ref = NodeRef::<leptos::html::Input>::new();

    let matches = Memo::new(move |_| {
        let query = find.query.get();
        if query.is_empty() {
            return Vec::new();
        }
        let match_case = smart_case(&query);
        store.editor.active_tab.with(|tab| {
            tab.as_ref()
                .map(|tab| find_matches(&tab.content, &query, match_case))
                .unwrap_or_default()
        })
    });

    let count_label = Memo::new(move |_| {
        if find.query.get().is_empty() {
            return String::new();
        }
        let matches = matches.get();
        if matches.is_empty() {
            return "No results".to_owned();
        }
        let index = find.index.get() % matches.len();
        format!("{} of {}", index + 1, matches.len())
    });

    // Focus and select the find input whenever the widget opens or ⌘F repeats.
    Effect::new(move |_| {
        let open = find.open.get();
        let _ = find.focus_seq.get();
        if !open {
            return;
        }
        if let Some(input) = find_input_ref.get() {
            let query = find.query.get_untracked();
            if input.value() != query {
                input.set_value(&query);
            }
            let _ = input.focus();
            input.select();
        }
    });

    // Mirror the replace text into its input when the box expands.
    Effect::new(move |_| {
        if !find.replace.get() {
            return;
        }
        if let Some(input) = replace_input_ref.get() {
            let replacement = find.replacement.get_untracked();
            if input.value() != replacement {
                input.set_value(&replacement);
            }
        }
    });

    let close = move || {
        store.close_find();
        if let Some(area) = textarea_ref.get() {
            let _ = area.focus();
        }
    };

    let on_find_keydown = move |event: web_sys::KeyboardEvent| match event.key().as_str() {
        "Enter" => {
            event.prevent_default();
            store.find_step(!event.shift_key());
        }
        "Escape" => {
            event.prevent_default();
            event.stop_propagation();
            close();
        }
        _ => {}
    };

    let on_replace_keydown = move |event: web_sys::KeyboardEvent| match event.key().as_str() {
        "Enter" => {
            event.prevent_default();
            if event.meta_key() {
                store.replace_all();
            } else {
                store.replace_current();
            }
        }
        "Escape" => {
            event.prevent_default();
            event.stop_propagation();
            close();
        }
        _ => {}
    };

    view! {
        <div
            class="find-widget"
            class:open=move || find.open.get()
            role="search"
            aria-label="find and replace"
        >
            <div class="find-row">
                <div class="find-field">
                    <img class="flaticon" src="/flaticon-search.png" alt="" />
                    <input
                        node_ref=find_input_ref
                        class="find-input"
                        placeholder="Find"
                        spellcheck="false"
                        autocomplete="off"
                        aria-label="find"
                        on:input=move |event| {
                            find.query.set(input_value(&event));
                            find.index.set(0);
                        }
                        on:keydown=on_find_keydown
                    />
                    <span class="find-count">{move || count_label.get()}</span>
                </div>
                <div class="find-actions">
                    <button
                        class="find-btn"
                        title="Previous Match (⇧Enter)"
                        aria-label="previous match"
                        on:click=move |_| store.find_step(false)
                    >
                        <ChevronUp />
                    </button>
                    <button
                        class="find-btn"
                        title="Next Match (Enter)"
                        aria-label="next match"
                        on:click=move |_| store.find_step(true)
                    >
                        <ChevronDown />
                    </button>
                    <button
                        class="find-btn find-toggle"
                        class:active=move || find.replace.get()
                        title="Toggle Replace (⌘⌥F)"
                        aria-label="toggle replace"
                        on:click=move |_| find.replace.update(|value| *value = !*value)
                    >
                        <ChevronRight />
                    </button>
                    <button
                        class="find-btn"
                        title="Close (Esc)"
                        aria-label="close find"
                        on:click=move |_| close()
                    >
                        <CloseIcon />
                    </button>
                </div>
            </div>
            <div class="find-row" class:collapsed=move || !find.replace.get()>
                <div class="find-field">
                    <img class="flaticon" src="/flaticon-apply.png" alt="" />
                    <input
                        node_ref=replace_input_ref
                        class="find-input"
                        placeholder="Replace"
                        spellcheck="false"
                        autocomplete="off"
                        aria-label="replace"
                        on:input=move |event| {
                            find.replacement.set(input_value(&event));
                        }
                        on:keydown=on_replace_keydown
                    />
                </div>
                <div class="find-actions">
                    <button
                        class="find-btn"
                        title="Replace (Enter)"
                        aria-label="replace"
                        on:click=move |_| store.replace_current()
                    >
                        <img class="flaticon" src="/flaticon-apply.png" alt="" />
                    </button>
                    <button
                        class="find-btn find-btn-wide"
                        title="Replace All (⌘Enter)"
                        on:click=move |_| store.replace_all()
                    >
                        "All"
                    </button>
                </div>
            </div>
        </div>
    }
}

fn input_value(event: &web_sys::Event) -> String {
    event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::HtmlInputElement>().ok())
        .map(|input| input.value())
        .unwrap_or_default()
}

/// Clamp a byte offset to the nearest char boundary at or below it.
fn clamp_boundary(content: &str, offset: usize) -> usize {
    let mut offset = offset.min(content.len());
    while !content.is_char_boundary(offset) {
        offset -= 1;
    }
    offset
}

fn update_cursor(store: AppStore, area: &web_sys::HtmlTextAreaElement) {
    let offset = area.selection_start().ok().flatten().unwrap_or(0) as usize;
    let content = store.editor.active_tab.with_untracked(|tab| {
        tab.as_ref()
            .map(|tab| tab.content.clone())
            .unwrap_or_default()
    });
    let (line, col) = cursor_position(&content, offset);
    store.set_cursor(line, col);
}

/// Convert a UTF-16 selection offset into 1-based line and character columns.
pub fn cursor_position(content: &str, utf16_offset: usize) -> (u32, u32) {
    let mut units = 0;
    let mut line = 1_u32;
    let mut col = 1_u32;
    for character in content.chars() {
        let len = character.len_utf16();
        if units + len > utf16_offset {
            break;
        }
        if character == '\n' {
            line += 1;
            col = 1;
        } else {
            col += 1;
        }
        units += len;
    }
    (line, col)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cursor_position_counts_lines_and_columns() {
        assert_eq!(cursor_position("", 0), (1, 1));
        assert_eq!(cursor_position("abc", 2), (1, 3));
        assert_eq!(cursor_position("abc\ndef", 4), (2, 1));
        assert_eq!(cursor_position("abc\ndef", 6), (2, 3));
    }

    #[test]
    fn cursor_position_handles_utf16_surrogates() {
        // "😀" is two UTF-16 code units and one char.
        assert_eq!(cursor_position("😀x", 2), (1, 2));
        assert_eq!(cursor_position("a\n😀", 4), (2, 2));
    }

    #[test]
    fn normalizes_relative_asset_paths() {
        assert_eq!(
            normalize_asset_path("/repo/docs/../img/./a.png"),
            "/repo/img/a.png"
        );
        assert_eq!(normalize_asset_path("a/b/../c.png"), "a/c.png");
    }
}
