use leptos::ev;
use leptos::prelude::*;

use crate::layout::{
    panel_max_height, Rect, RegionId, ResizeEdge, Size, LayoutState, PANEL_HEIGHT_MIN,
    SIDEBAR_WIDTH_MAX, SIDEBAR_WIDTH_MIN,
};
use crate::layout::{default_region_rect, viewport_size};

const KEYBOARD_STEP: f64 = 8.0;

#[derive(Clone, Copy)]
struct DragState {
    pointer_id: i32,
    start_x: f64,
    start_y: f64,
    start_rect: Rect,
}

fn document_body() -> Option<web_sys::HtmlElement> {
    web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.body())
}

fn begin_body_drag(edge: ResizeEdge) {
    let Some(body) = document_body() else {
        return;
    };
    let style = body.style();
    let _ = style.set_property("user-select", "none");
    let _ = style.set_property("cursor", edge.cursor());
    let class = if edge.has_north() || edge.has_south() {
        "resizing-h"
    } else {
        "resizing-v"
    };
    let _ = body.class_list().add_1(class);
}

fn end_body_drag() {
    let Some(body) = document_body() else {
        return;
    };
    let style = body.style();
    let _ = style.remove_property("user-select");
    let _ = style.remove_property("cursor");
    let _ = body.class_list().remove_1("resizing-v");
    let _ = body.class_list().remove_1("resizing-h");
}

fn display_value(layout: LayoutState, region: RegionId, edge: ResizeEdge) -> String {
    let config = layout.layout.with(|layout| layout.region(region));
    if edge.has_east() || edge.has_west() {
        format!("{:.0}", config.rect.width)
    } else {
        format!("{:.0}", config.rect.height)
    }
}

fn min_value(layout: LayoutState, region: RegionId, edge: ResizeEdge) -> f64 {
    let config = layout.layout.with(|layout| layout.region(region));
    if edge.has_east() || edge.has_west() {
        config.min_size.width
    } else {
        config.min_size.height
    }
}

fn max_value(layout: LayoutState, region: RegionId, edge: ResizeEdge) -> f64 {
    let config = layout.layout.with(|layout| layout.region(region));
    if edge.has_east() || edge.has_west() {
        config
            .max_size
            .map(|size| size.width)
            .unwrap_or_else(|| viewport_size().0)
    } else if region == RegionId::BottomPanel {
        panel_max_height(viewport_size().1)
    } else {
        config
            .max_size
            .map(|size| size.height)
            .unwrap_or_else(|| viewport_size().1)
    }
}

fn jump_extreme(layout: LayoutState, region: RegionId, edge: ResizeEdge, maximum: bool) {
    match region {
        RegionId::Explorer if !layout.floating(region) => {
            let width = if maximum {
                SIDEBAR_WIDTH_MAX
            } else {
                SIDEBAR_WIDTH_MIN
            };
            layout.set_sidebar_width(width);
        }
        RegionId::BottomPanel if !layout.floating(region) => {
            let height = if maximum {
                layout.panel_max_height()
            } else {
                PANEL_HEIGHT_MIN
            };
            layout.set_panel_height(height);
        }
        _ => {
            let (viewport_width, viewport_height) = viewport_size();
            let config = layout.layout.with_untracked(|layout| layout.region(region));
            let mut rect = config.rect;
            let min = config.min_size;
            let max = config.max_size.unwrap_or(Size::new(viewport_width, viewport_height));
            if edge.has_east() || edge.has_west() {
                rect.width = if maximum { max.width } else { min.width };
            }
            if edge.has_north() || edge.has_south() {
                rect.height = if maximum {
                    max.height
                } else {
                    min.height
                };
            }
            layout.set_region_rect(region, rect);
        }
    }
}

#[component]
pub fn ResizeHandle(
    region: RegionId,
    edge: ResizeEdge,
    #[prop(into)] class: String,
    #[prop(into)] label: String,
) -> impl IntoView {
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
        end_body_drag();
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
        layout.resize_region(region, edge, dx, dy, state.start_rect);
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

    let orientation = if edge.has_north() || edge.has_south() {
        "horizontal"
    } else {
        "vertical"
    };

    view! {
        <div
            node_ref=node_ref
            class=class
            class:dragging=move || drag.get().is_some()
            role="separator"
            tabindex="0"
            aria-orientation=orientation
            aria-label=label
            aria-controls=region.element_id()
            aria-valuemin=move || format!("{:.0}", min_value(layout, region, edge))
            aria-valuemax=move || format!("{:.0}", max_value(layout, region, edge))
            aria-valuenow=move || display_value(layout, region, edge)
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
                let start_rect = layout.layout.with_untracked(|layout| layout.region(region).rect);
                drag.set(Some(DragState {
                    pointer_id,
                    start_x: f64::from(event.client_x()),
                    start_y: f64::from(event.client_y()),
                    start_rect,
                }));
                begin_body_drag(edge);
                crate::bridge::blur_terminal();
            }
            on:lostpointercapture=move |_| end_drag(None)
            on:keydown=move |event: web_sys::KeyboardEvent| {
                let start_rect = layout.layout.with_untracked(|layout| layout.region(region).rect);
                match event.key().as_str() {
                    "ArrowLeft" => {
                        event.prevent_default();
                        layout.resize_region(region, edge, -KEYBOARD_STEP, 0.0, start_rect);
                    }
                    "ArrowRight" => {
                        event.prevent_default();
                        layout.resize_region(region, edge, KEYBOARD_STEP, 0.0, start_rect);
                    }
                    "ArrowUp" => {
                        event.prevent_default();
                        layout.resize_region(region, edge, 0.0, -KEYBOARD_STEP, start_rect);
                    }
                    "ArrowDown" => {
                        event.prevent_default();
                        layout.resize_region(region, edge, 0.0, KEYBOARD_STEP, start_rect);
                    }
                    "Home" => {
                        event.prevent_default();
                        jump_extreme(layout, region, edge, false);
                    }
                    "End" => {
                        event.prevent_default();
                        jump_extreme(layout, region, edge, true);
                    }
                    _ => {}
                }
            }
            on:dblclick=move |_| {
                if layout.floating(region) {
                    layout.reset_region_size(region);
                } else {
                    match region {
                        RegionId::Explorer => {
                            let default = default_region_rect(RegionId::Explorer);
                            layout.set_sidebar_width(default.width);
                        }
                        RegionId::BottomPanel => {
                            let default = default_region_rect(RegionId::BottomPanel);
                            layout.set_panel_height(default.height);
                        }
                        _ => layout.reset_region_size(region),
                    }
                }
            }
        ></div>
    }
}

#[component]
pub fn VerticalHandle() -> impl IntoView {
    view! {
        <ResizeHandle
            region=RegionId::Explorer
            edge=ResizeEdge::East
            class="resize-handle-v"
            label="Resize explorer"
        />
    }
}

#[component]
pub fn HorizontalHandle() -> impl IntoView {
    view! {
        <ResizeHandle
            region=RegionId::BottomPanel
            edge=ResizeEdge::North
            class="resize-handle-h"
            label="Resize panel"
        />
    }
}
