use leptos::ev;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

use crate::layout::{LayoutState, Rect, RegionId, ResizeEdge};

use super::activity_bar::ActivityBar;
use super::editor_pane::EditorPane;
use super::file_tree::FileTree;
use super::resize_handle::ResizeHandle;
use super::status_bar::StatusBar;
use super::terminal_pane::TerminalPane;
use super::title_bar::TitleBar;

#[derive(Clone, Copy)]
struct WindowDrag {
    pointer_id: i32,
    start_x: f64,
    start_y: f64,
    start_rect: Rect,
}

fn set_body_class(active: bool) {
    if let Some(body) = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.body())
    {
        if active {
            let _ = body.class_list().add_1("floating-dragging");
            let _ = body.style().set_property("user-select", "none");
        } else {
            let _ = body.class_list().remove_1("floating-dragging");
            let _ = body.style().remove_property("user-select");
        }
    }
}

#[component]
pub fn FloatingLayer() -> impl IntoView {
    let layout = expect_context::<LayoutState>();
    view! {
        <div class="floating-layer" aria-live="off">
            {move || {
                layout
                    .layout
                    .get()
                    .regions
                    .iter()
                    .filter(|(_, config)| config.visible && config.floating)
                    .map(|(region, _)| view! { <FloatingWindow region=*region /> })
                    .collect_view()
            }}
        </div>
    }
}

#[component]
pub fn FloatingWindow(region: RegionId) -> impl IntoView {
    let layout = expect_context::<LayoutState>();
    let node_ref = NodeRef::<leptos::html::Section>::new();
    let drag = RwSignal::new(None::<WindowDrag>);

    let end_drag = move |pointer_id: Option<i32>| {
        let Some(state) = drag.get_untracked() else {
            return;
        };
        if let Some(pointer_id) = pointer_id {
            if pointer_id != state.pointer_id {
                return;
            }
        }
        drag.set(None);
        if let Some(element) = node_ref.get() {
            if element.has_pointer_capture(state.pointer_id) {
                let _ = element.release_pointer_capture(state.pointer_id);
            }
        }
        set_body_class(false);
    };

    let on_pointer_move = window_event_listener(ev::pointermove, move |event| {
        let Some(state) = drag.get_untracked() else {
            return;
        };
        if event.pointer_id() != state.pointer_id {
            return;
        }
        let dx = f64::from(event.client_x()) - state.start_x;
        let dy = f64::from(event.client_y()) - state.start_y;
        layout.move_floating(region, state.start_rect.x + dx, state.start_rect.y + dy);
    });
    let on_pointer_up = window_event_listener(ev::pointerup, move |event| {
        end_drag(Some(event.pointer_id()));
    });
    let on_pointer_cancel = window_event_listener(ev::pointercancel, move |event| {
        end_drag(Some(event.pointer_id()));
    });
    let on_blur = window_event_listener(ev::blur, move |_| end_drag(None));

    on_cleanup(move || {
        end_drag(None);
        on_pointer_move.remove();
        on_pointer_up.remove();
        on_pointer_cancel.remove();
        on_blur.remove();
    });

    let style = move || {
        let config = layout.layout.with(|layout| layout.region(region));
        format!(
            "left: {}px; top: {}px; width: {}px; height: {}px; z-index: {};",
            config.rect.x, config.rect.y, config.rect.width, config.rect.height, config.z
        )
    };
    let label = region.label();
    let title = format!("{} window", label);
    let content = move || match region {
        RegionId::TitleBar => view! { <TitleBar /> }.into_any(),
        RegionId::ActivityBar => view! { <ActivityBar /> }.into_any(),
        RegionId::Explorer => view! { <FileTree /> }.into_any(),
        RegionId::Editor => view! { <EditorPane /> }.into_any(),
        RegionId::BottomPanel => view! { <TerminalPane /> }.into_any(),
        RegionId::StatusBar => view! { <StatusBar /> }.into_any(),
    };

    let handles = [
        (ResizeEdge::North, "floating-resize n", "Resize window top"),
        (
            ResizeEdge::South,
            "floating-resize s",
            "Resize window bottom",
        ),
        (
            ResizeEdge::East,
            "floating-resize e",
            "Resize window right",
        ),
        (
            ResizeEdge::West,
            "floating-resize w",
            "Resize window left",
        ),
        (
            ResizeEdge::NorthWest,
            "floating-resize nw",
            "Resize window top left",
        ),
        (
            ResizeEdge::NorthEast,
            "floating-resize ne",
            "Resize window top right",
        ),
        (
            ResizeEdge::SouthWest,
            "floating-resize sw",
            "Resize window bottom left",
        ),
        (
            ResizeEdge::SouthEast,
            "floating-resize se",
            "Resize window bottom right",
        ),
    ];

    view! {
        <section
            node_ref=node_ref
            class="floating-window"
            class:active=move || layout.active_floating.get() == Some(region)
            style=style
            role="dialog"
            aria-modal="false"
            aria-label=title.clone()
            on:pointerdown=move |event| {
                if drag.get_untracked().is_none() {
                    layout.bring_to_front(region);
                    layout.active_floating.set(Some(region));
                }
                let _ = event;
            }
        >
            <header
                class="floating-titlebar"
                on:pointerdown=move |event: web_sys::PointerEvent| {
                    if event.button() != 0 {
                        return;
                    }
                    if event
                        .target()
                        .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
                        .and_then(|element| element.closest("button").ok().flatten())
                        .is_some()
                    {
                        return;
                    }
                    event.stop_propagation();
                    event.prevent_default();
                    layout.bring_to_front(region);
                    layout.active_floating.set(Some(region));
                    crate::bridge::blur_terminal();
                    let start_rect =
                        layout.layout.with_untracked(|layout| layout.region(region).rect);
                    let pointer_id = event.pointer_id();
                    if let Some(element) = node_ref.get() {
                        let _ = element.set_pointer_capture(pointer_id);
                    }
                    drag.set(Some(WindowDrag {
                        pointer_id,
                        start_x: f64::from(event.client_x()),
                        start_y: f64::from(event.client_y()),
                        start_rect,
                    }));
                    set_body_class(true);
                }
                on:lostpointercapture=move |_| end_drag(None)
            >
                <span class="floating-grip" aria-hidden="true">
                    <svg class="grip-icon" width="10" height="14" viewBox="0 0 10 14">
                        <circle cx="2.5" cy="2.5" r="1.2" fill="currentColor"></circle>
                        <circle cx="7.5" cy="2.5" r="1.2" fill="currentColor"></circle>
                        <circle cx="2.5" cy="7" r="1.2" fill="currentColor"></circle>
                        <circle cx="7.5" cy="7" r="1.2" fill="currentColor"></circle>
                        <circle cx="2.5" cy="11.5" r="1.2" fill="currentColor"></circle>
                        <circle cx="7.5" cy="11.5" r="1.2" fill="currentColor"></circle>
                    </svg>
                </span>
                <span class="floating-title">{label}</span>
                <div class="floating-actions">
                    <button
                        type="button"
                        class="icon-btn small"
                        title="Dock back"
                        aria-label=format!("Dock {} back", label)
                        on:click=move |_| layout.re_dock_region(region)
                    >
                        "⇲"
                    </button>
                    <button
                        type="button"
                        class="icon-btn small"
                        title="Close"
                        aria-label=format!("Close {}", label)
                        on:click=move |_| layout.close_floating(region)
                    >
                        "×"
                    </button>
                </div>
            </header>
            <div class="floating-content">{content}</div>
            {handles
                .into_iter()
                .map(|(edge, class, label)| {
                    view! {
                        <ResizeHandle region=region edge=edge class=class label=label />
                    }
                })
                .collect_view()}
        </section>
    }
}
