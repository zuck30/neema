use leptos::ev;
use leptos::prelude::*;

use crate::layout::{LayoutState, PANEL_HEIGHT_MIN, SIDEBAR_WIDTH_MAX, SIDEBAR_WIDTH_MIN};

const KEYBOARD_STEP: f64 = 8.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Axis {
    Vertical,
    Horizontal,
}

impl Axis {
    fn css_class(self) -> &'static str {
        match self {
            Self::Vertical => "resizing-v",
            Self::Horizontal => "resizing-h",
        }
    }

    fn cursor(self) -> &'static str {
        match self {
            Self::Vertical => "col-resize",
            Self::Horizontal => "row-resize",
        }
    }
}

#[derive(Clone, Copy)]
struct DragState {
    pointer_id: i32,
    start_pos: f64,
    start_size: f64,
}

fn document_body() -> Option<web_sys::HtmlElement> {
    web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.body())
}

fn begin_body_drag(axis: Axis) {
    let Some(body) = document_body() else {
        return;
    };
    let style = body.style();
    let _ = style.set_property("user-select", "none");
    let _ = style.set_property("cursor", axis.cursor());
    let _ = body.class_list().add_1(axis.css_class());
}

fn end_body_drag(axis: Axis) {
    let Some(body) = document_body() else {
        return;
    };
    let style = body.style();
    let _ = style.remove_property("user-select");
    let _ = style.remove_property("cursor");
    let _ = body.class_list().remove_1(axis.css_class());
}

#[component]
pub fn VerticalHandle() -> impl IntoView {
    let layout = expect_context::<LayoutState>();
    let node_ref = NodeRef::<leptos::html::Div>::new();
    let drag = RwSignal::new(None::<DragState>);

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
        end_body_drag(Axis::Vertical);
    };

    let on_pointer_move = window_event_listener(ev::pointermove, move |event| {
        let Some(state) = drag.get_untracked() else {
            return;
        };
        if event.pointer_id() != state.pointer_id {
            return;
        }
        let delta = f64::from(event.client_x()) - state.start_pos;
        layout.set_sidebar_width(state.start_size + delta);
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

    view! {
        <div
            node_ref=node_ref
            class="resize-handle-v"
            class:dragging=move || drag.get().is_some()
            role="separator"
            tabindex="0"
            aria-orientation="vertical"
            aria-label="Resize explorer"
            aria-controls="explorer"
            aria-valuemin=SIDEBAR_WIDTH_MIN
            aria-valuemax=SIDEBAR_WIDTH_MAX
            aria-valuenow=move || format!("{:.0}", layout.sidebar_width.get())
            on:pointerdown=move |event: web_sys::PointerEvent| {
                if event.button() != 0 {
                    return;
                }
                event.stop_propagation();
                event.prevent_default();
                let Some(element) = node_ref.get() else {
                    return;
                };
                let _ = element.focus();
                let pointer_id = event.pointer_id();
                let _ = element.set_pointer_capture(pointer_id);
                drag.set(Some(DragState {
                    pointer_id,
                    start_pos: f64::from(event.client_x()),
                    start_size: layout.sidebar_width.get_untracked(),
                }));
                begin_body_drag(Axis::Vertical);
            }
            on:lostpointercapture=move |_| end_drag(None)
            on:keydown=move |event: web_sys::KeyboardEvent| {
                match event.key().as_str() {
                    "ArrowLeft" => {
                        event.prevent_default();
                        layout.set_sidebar_width(layout.sidebar_width.get_untracked() - KEYBOARD_STEP);
                    }
                    "ArrowRight" => {
                        event.prevent_default();
                        layout.set_sidebar_width(layout.sidebar_width.get_untracked() + KEYBOARD_STEP);
                    }
                    "Home" => {
                        event.prevent_default();
                        layout.set_sidebar_width(SIDEBAR_WIDTH_MIN);
                    }
                    "End" => {
                        event.prevent_default();
                        layout.set_sidebar_width(SIDEBAR_WIDTH_MAX);
                    }
                    _ => {}
                }
            }
            on:dblclick=move |_| layout.reset_sidebar_width()
        ></div>
    }
}

#[component]
pub fn HorizontalHandle() -> impl IntoView {
    let layout = expect_context::<LayoutState>();
    let node_ref = NodeRef::<leptos::html::Div>::new();
    let drag = RwSignal::new(None::<DragState>);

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
        end_body_drag(Axis::Horizontal);
    };

    let on_pointer_move = window_event_listener(ev::pointermove, move |event| {
        let Some(state) = drag.get_untracked() else {
            return;
        };
        if event.pointer_id() != state.pointer_id {
            return;
        }
        let delta = state.start_pos - f64::from(event.client_y());
        layout.set_panel_height(state.start_size + delta);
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

    view! {
        <div
            node_ref=node_ref
            class="resize-handle-h"
            class:dragging=move || drag.get().is_some()
            role="separator"
            tabindex="0"
            aria-orientation="horizontal"
            aria-label="Resize panel"
            aria-controls="bottom-panel"
            aria-valuemin=PANEL_HEIGHT_MIN
            aria-valuemax=move || format!("{:.0}", layout.panel_max_height())
            aria-valuenow=move || format!("{:.0}", layout.panel_height.get())
            on:pointerdown=move |event: web_sys::PointerEvent| {
                if event.button() != 0 {
                    return;
                }
                event.stop_propagation();
                event.prevent_default();
                let Some(element) = node_ref.get() else {
                    return;
                };
                let _ = element.focus();
                let pointer_id = event.pointer_id();
                let _ = element.set_pointer_capture(pointer_id);
                drag.set(Some(DragState {
                    pointer_id,
                    start_pos: f64::from(event.client_y()),
                    start_size: layout.panel_height.get_untracked(),
                }));
                begin_body_drag(Axis::Horizontal);
            }
            on:lostpointercapture=move |_| end_drag(None)
            on:keydown=move |event: web_sys::KeyboardEvent| {
                match event.key().as_str() {
                    "ArrowUp" => {
                        event.prevent_default();
                        layout.set_panel_height(layout.panel_height.get_untracked() + KEYBOARD_STEP);
                    }
                    "ArrowDown" => {
                        event.prevent_default();
                        layout.set_panel_height(layout.panel_height.get_untracked() - KEYBOARD_STEP);
                    }
                    "Home" => {
                        event.prevent_default();
                        layout.set_panel_height(PANEL_HEIGHT_MIN);
                    }
                    "End" => {
                        event.prevent_default();
                        layout.set_panel_height(layout.panel_max_height());
                    }
                    _ => {}
                }
            }
            on:dblclick=move |_| layout.reset_panel_height()
        ></div>
    }
}
