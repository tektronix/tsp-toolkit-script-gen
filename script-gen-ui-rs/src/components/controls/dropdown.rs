use dioxus::prelude::*;

use super::automation_id;

#[component]
pub fn Dropdown(
    label: String,
    automation_id: String,
    selected: String,
    options: Vec<String>,
    #[props(default)] disabled: bool,
    on_change: EventHandler<String>,
) -> Element {
    let aria = self::automation_id(&automation_id, disabled);
    rsx! {
        div { class: "dropdown",
            label { "{label}" }
            select {
                aria_label: "{aria}",
                disabled,
                value: "{selected}",
                onchange: move |evt| on_change.call(evt.value()),
                for option in options.iter() {
                    option {
                        key: "{option}",
                        value: "{option}",
                        selected: *option == selected,
                        "{option}"
                    }
                }
            }
        }
    }
}
