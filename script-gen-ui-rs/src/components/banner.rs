use dioxus::prelude::*;

use crate::services::status::use_status;

/// Global status banner, equivalent to `banner-display`.
#[component]
pub fn Banner() -> Element {
    let status = use_status();
    let entries = status.entries();
    rsx! {
        if !entries.is_empty() {
            div { class: "banner-list",
                for entry in entries.iter() {
                    div { class: "banner-display {entry.status.status_type.css_class()}",
                        span {
                            class: "status-message",
                            title: "{entry.status.message}",
                            "{entry.status.message}"
                        }
                    }
                }
            }
        }
    }
}

/// Shown when the selected system configuration has no usable channels.
#[component]
pub fn EmptyConfig() -> Element {
    rsx! {
        div { class: "empty-config",
            p {
                "Script generation requires channels from a selected system configuration."
                br {}
                br {}
                "Please select a system configuration that includes:"
                br {}
                " An MP5000-series mainframe"
                br {}
                " Supported MP5000-series modules in the slots"
                br {}
                " Located in the localnode or one of the TSP-Link nodes"
            }
        }
    }
}
