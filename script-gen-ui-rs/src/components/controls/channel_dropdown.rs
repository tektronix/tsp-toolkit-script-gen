use dioxus::prelude::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelOption {
    pub value: String,
    pub is_valid: bool,
}

/// Device selector for a channel. Options whose device no longer matches the
/// connected system are rendered with the invalid style.
#[component]
pub fn ChannelDropdown(
    label: String,
    automation_id: String,
    selected: String,
    options: Vec<ChannelOption>,
    on_change: EventHandler<String>,
) -> Element {
    let selected_invalid = options
        .iter()
        .find(|o| o.value == selected)
        .is_some_and(|o| !o.is_valid);
    let class = if selected_invalid {
        "invalid-select"
    } else {
        ""
    };

    rsx! {
        div { class: "channel-dropdown",
            label { "{label}" }
            select {
                aria_label: "{automation_id}",
                class: "{class}",
                value: "{selected}",
                onchange: move |evt| on_change.call(evt.value()),
                for option in options.iter() {
                    option {
                        key: "{option.value}",
                        value: "{option.value}",
                        class: if option.is_valid { "" } else { "invalid-option" },
                        selected: option.value == selected,
                        "{option.value}"
                    }
                }
            }
        }
    }
}
