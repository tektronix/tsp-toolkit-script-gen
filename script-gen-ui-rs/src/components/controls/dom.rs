//! Small helpers for reaching the underlying DOM from Dioxus events.

use dioxus::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::HtmlInputElement;

fn input_from_event(event: &web_sys::Event) -> Option<HtmlInputElement> {
    event.target()?.dyn_into::<HtmlInputElement>().ok()
}

pub fn input_from_focus(evt: &Event<FocusData>) -> Option<HtmlInputElement> {
    evt.data()
        .downcast::<web_sys::FocusEvent>()
        .and_then(|e| input_from_event(e))
}

pub fn input_from_keyboard(evt: &Event<KeyboardData>) -> Option<HtmlInputElement> {
    evt.data()
        .downcast::<web_sys::KeyboardEvent>()
        .and_then(|e| input_from_event(e))
}

/// Scrolls the element with the given id into view (centred, smooth).
pub fn scroll_into_view(id: &str) {
    let Some(document) = web_sys::window().and_then(|w| w.document()) else {
        return;
    };
    if let Some(el) = document.get_element_by_id(id) {
        let options = web_sys::ScrollIntoViewOptions::new();
        options.set_behavior(web_sys::ScrollBehavior::Smooth);
        options.set_block(web_sys::ScrollLogicalPosition::Center);
        el.scroll_into_view_with_scroll_into_view_options(&options);
    }
}
