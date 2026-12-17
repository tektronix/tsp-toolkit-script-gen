//! Minimal draggable popup, replacing Angular CDK's `cdkDrag`. The element
//! starts centred in the viewport (or at `initial_position`) and can be moved
//! by dragging the header. A full-screen overlay captures mouse events while
//! dragging so the popup keeps following the cursor outside its own bounds.

use dioxus::prelude::*;
use wasm_bindgen::JsCast;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub left: f64,
    pub top: f64,
}

#[derive(Debug, Clone, Copy)]
struct DragState {
    offset_x: f64,
    offset_y: f64,
}

#[component]
pub fn Draggable(
    #[props(default)] class: String,
    #[props(default)] aria_label: String,
    initial_position: Option<Position>,
    #[props(default)] on_position_change: Option<EventHandler<Position>>,
    header: Element,
    children: Element,
) -> Element {
    let mut position = use_signal(|| initial_position);
    let mut drag = use_signal(|| None::<DragState>);

    // `transform: none` is explicit because the centred style it replaces sets
    // a transform, and the stale value would otherwise offset the popup by
    // half its size.
    let style = match position() {
        Some(p) => format!(
            "position: fixed; left: {}px; top: {}px; margin: 0; transform: none;",
            p.left, p.top
        ),
        None => {
            "position: fixed; left: 50%; top: 50%; transform: translate(-50%, -50%);".to_string()
        }
    };

    let start_drag = move |evt: MouseEvent| {
        if let Some(e) = evt.data().downcast::<web_sys::MouseEvent>() {
            // Dioxus handles events at the document root, so `current_target`
            // is not the handle; walk up from the real target instead.
            let target = e
                .target()
                .and_then(|t| t.dyn_into::<web_sys::Element>().ok());
            let Some(target) = target else {
                return;
            };
            // Don't start dragging from form controls so they stay usable.
            if target
                .closest("input, select, button, svg, textarea")
                .ok()
                .flatten()
                .is_some()
            {
                return;
            }
            let rect = target
                .closest(".draggable-popup")
                .ok()
                .flatten()
                .map(|popup| popup.get_bounding_client_rect());
            if let Some(rect) = rect {
                position.set(Some(Position {
                    left: rect.left(),
                    top: rect.top(),
                }));
                drag.set(Some(DragState {
                    offset_x: f64::from(e.client_x()) - rect.left(),
                    offset_y: f64::from(e.client_y()) - rect.top(),
                }));
            }
        }
        evt.prevent_default();
    };

    let on_move = move |evt: MouseEvent| {
        if let Some(state) = drag() {
            let coords = evt.data().client_coordinates();
            let (vw, vh) = viewport();
            position.set(Some(Position {
                left: (coords.x - state.offset_x).clamp(0.0, (vw - 40.0).max(0.0)),
                top: (coords.y - state.offset_y).clamp(0.0, (vh - 40.0).max(0.0)),
            }));
        }
    };

    let end_drag = move |_| {
        if drag().is_some() {
            drag.set(None);
            if let (Some(handler), Some(p)) = (&on_position_change, position()) {
                handler.call(p);
            }
        }
    };

    rsx! {
        div {
            class: "draggable-popup {class}",
            aria_label: if aria_label.is_empty() { None } else { Some(aria_label.clone()) },
            style: "{style}",
            div { class: "draggable-handle", onmousedown: start_drag, {header} }
            {children}
        }
        if drag().is_some() {
            div {
                class: "drag-overlay",
                onmousemove: on_move,
                onmouseup: end_drag,
                onmouseleave: end_drag,
            }
        }
    }
}

fn viewport() -> (f64, f64) {
    let window = web_sys::window();
    let w = window
        .as_ref()
        .and_then(|w| w.inner_width().ok())
        .and_then(|v| v.as_f64())
        .unwrap_or(f64::MAX);
    let h = window
        .as_ref()
        .and_then(|w| w.inner_height().ok())
        .and_then(|v| v.as_f64())
        .unwrap_or(f64::MAX);
    (w, h)
}
