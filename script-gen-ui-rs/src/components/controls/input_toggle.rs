use dioxus::prelude::*;

/// Segmented toggle (e.g. `LIN | LOG | LIST`).
#[component]
pub fn InputToggle(
    #[props(default)] label: String,
    automation_id: String,
    options: Vec<String>,
    selected: String,
    #[props(default)] disabled: bool,
    on_change: EventHandler<String>,
) -> Element {
    rsx! {
        div { class: "toggle-container",
            if !label.is_empty() {
                span { class: "toggle-label", "{label}" }
            }
            div { class: "toggle-options-box",
                table { aria_label: "{automation_id}",
                    tr {
                        for option in options.iter().cloned() {
                            td {
                                key: "{option}",
                                class: "toggle-option",
                                class: if option == selected { "selected" },
                                class: if disabled { "disabled" },
                                aria_label: if disabled { "{option}1Disabled" } else { "{option}1" },
                                onclick: {
                                    let option = option.clone();
                                    let selected = selected.clone();
                                    move |_| {
                                        if !disabled && option != selected {
                                            on_change.call(option.clone());
                                        }
                                    }
                                },
                                "{option}"
                            }
                        }
                    }
                }
            }
        }
    }
}
