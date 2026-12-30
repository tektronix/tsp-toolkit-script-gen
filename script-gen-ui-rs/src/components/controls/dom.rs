//! Small helpers for reaching the underlying DOM from Dioxus events.

use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;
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

/// Scrolls the element with the given id just far enough to be visible.
pub fn scroll_nearest(id: &str) {
    let Some(document) = web_sys::window().and_then(|w| w.document()) else {
        return;
    };
    if let Some(el) = document.get_element_by_id(id) {
        let options = web_sys::ScrollIntoViewOptions::new();
        options.set_block(web_sys::ScrollLogicalPosition::Nearest);
        el.scroll_into_view_with_scroll_into_view_options(&options);
    }
}

/// After the browser moves focus (e.g. on Tab), selects the contents of the
/// newly focused text input so typing replaces the value.
pub fn select_focused_input_soon() {
    spawn(async move {
        TimeoutFuture::new(0).await;
        let active = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.active_element());
        if let Some(input) = active.and_then(|el| el.dyn_into::<HtmlInputElement>().ok()) {
            input.select();
        }
    });
}
