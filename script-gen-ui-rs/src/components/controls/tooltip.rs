use dioxus::prelude::*;

/// Simple positioned tooltip shown while `visible` is true.
#[component]
pub fn Tooltip(
    text: String,
    #[props(default = String::from("top"))] position: String,
    #[props(default)] class: String,
    visible: bool,
) -> Element {
    rsx! {
        if visible {
            span { class: "tooltip-content {position} {class}", "{text}" }
        }
    }
}
