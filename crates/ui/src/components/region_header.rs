use leptos::ev;
use leptos::prelude::*;

use crate::layout::{LayoutState, RegionId};
use crate::store::AppStore;

#[component]
pub fn RegionHeader(
    region: RegionId,
    #[prop(into)] label: String,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let layout = expect_context::<LayoutState>();
    let store = expect_context::<AppStore>();
    let node_ref = NodeRef::<leptos::html::Button>::new();
    let pointer_id = StoredValue::new(None::<i32>);

    let is_active_drag = move || {
        layout
            .drag
            .get()
            .is_some_and(|state| state.region == region)
    };

    let cancel_drag = move || {
        if is_active_drag() {
            layout.cancel_region_drag();
            if let (Some(element), Some(id)) = (node_ref.get(), pointer_id.get_value()) {
                if element.has_pointer_capture(id) {
                    let _ = element.release_pointer_capture(id);
                }
            }
            pointer_id.set_value(None);
        }
    };

    let on_pointer_move = window_event_listener(ev::pointermove, move |event| {
        if let Some(state) = layout.drag.get_untracked() {
            if state.region == region {
                layout.update_region_drag(f64::from(event.client_x()), f64::from(event.client_y()));
            }
        }
    });

    let finish_drag = move |id: Option<i32>| {
        let active = layout
            .drag
            .get_untracked()
            .is_some_and(|state| state.region == region);
        if !active {
            return;
        }
        if let (Some(id), Some(element)) = (id, node_ref.get()) {
            if element.has_pointer_capture(id) {
                let _ = element.release_pointer_capture(id);
            }
        }
        pointer_id.set_value(None);
        layout.finish_region_drag();
    };

    let on_pointer_up = window_event_listener(ev::pointerup, move |event| {
        finish_drag(Some(event.pointer_id()));
    });
    let on_pointer_cancel = window_event_listener(ev::pointercancel, move |event| {
        if pointer_id.get_value() == Some(event.pointer_id()) {
            cancel_drag();
        }
    });
    let on_blur = window_event_listener(ev::blur, move |_| cancel_drag());
    let on_keydown = window_event_listener(ev::keydown, move |event| {
        if event.key() == "Escape" && is_active_drag() {
            event.prevent_default();
            event.stop_propagation();
            cancel_drag();
        }
    });

    on_cleanup(move || {
        cancel_drag();
        on_pointer_move.remove();
        on_pointer_up.remove();
        on_pointer_cancel.remove();
        on_blur.remove();
        on_keydown.remove();
    });

    let grip = view! {
        <svg class="grip-icon" width="10" height="14" viewBox="0 0 10 14" aria-hidden="true">
            <circle cx="2.5" cy="2.5" r="1.2" fill="currentColor"></circle>
            <circle cx="7.5" cy="2.5" r="1.2" fill="currentColor"></circle>
            <circle cx="2.5" cy="7" r="1.2" fill="currentColor"></circle>
            <circle cx="7.5" cy="7" r="1.2" fill="currentColor"></circle>
            <circle cx="2.5" cy="11.5" r="1.2" fill="currentColor"></circle>
            <circle cx="7.5" cy="11.5" r="1.2" fill="currentColor"></circle>
        </svg>
    };
    let class = format!("region-grip {class}");

    view! {
        <button
            node_ref=node_ref
            type="button"
            class=class
            class:dragging=is_active_drag
            aria-label=format!("Move {}", label)
            title=format!("Drag to move or dock {}. Double-click to maximize.", label)
            on:pointerdown=move |event: web_sys::PointerEvent| {
                if event.button() != 0 {
                    return;
                }
                event.stop_propagation();
                event.prevent_default();
                if let Some(element) = node_ref.get() {
                    let _ = element.focus();
                    let id = event.pointer_id();
                    let _ = element.set_pointer_capture(id);
                    pointer_id.set_value(Some(id));
                }
                layout.start_region_drag(
                    region,
                    f64::from(event.client_x()),
                    f64::from(event.client_y()),
                );
            }
            on:lostpointercapture=move |_| cancel_drag()
            on:keydown=move |event: web_sys::KeyboardEvent| {
                if event.key() == "Enter" || event.key() == " " {
                    event.prevent_default();
                    if region == RegionId::BottomPanel {
                        store.toggle_terminal_maximized();
                    } else {
                        layout.toggle_region_maximized(region);
                    }
                }
            }
            on:dblclick=move |event| {
                event.stop_propagation();
                if region == RegionId::BottomPanel {
                    store.toggle_terminal_maximized();
                } else {
                    layout.toggle_region_maximized(region);
                }
            }
        >
            {grip}
            <span class="region-grip-label">{label.clone()}</span>
        </button>
    }
}
