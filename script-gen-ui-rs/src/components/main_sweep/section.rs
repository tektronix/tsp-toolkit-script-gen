use dioxus::prelude::*;

use super::state::{ChannelKind, Hover, MainState};
use crate::components::controls::{Icon, IconKind, Tooltip};

/// "Bias" / "Step" / "Sweep" row with the expander chevron and the add button.
#[component]
pub fn SectionHeader(
    kind: ChannelKind,
    title: String,
    has_channels: bool,
    has_available: bool,
    show_add: bool,
    expanded: bool,
) -> Element {
    let mut state = use_context::<MainState>();
    let name = title.clone();
    let expander_label = if has_channels {
        format!("{name}Expander")
    } else {
        format!("{name}Expander-Disabled")
    };
    let add_label = if has_available {
        format!("add{name}")
    } else {
        format!("add{name}-Disabled")
    };
    let hover = *state.hover.read();
    let expander_tooltip = !has_channels && has_available && hover == Some(Hover::Expander(kind));
    let add_tooltip = !has_available && hover == Some(Hover::Add(kind));
    let lower = kind.as_str();

    rsx! {
        div { class: "expander",
            div { style: "display: flex",
                span { style: "position: relative; display: flex",
                    button {
                        class: "button-icon",
                        aria_label: "{expander_label}",
                        disabled: !has_channels,
                        onclick: move |_| state.toggle_section(kind),
                        onmouseenter: move |_| state.hover.set(Some(Hover::Expander(kind))),
                        onmouseleave: move |_| state.hover.set(None),
                        Icon {
                            kind: if has_channels && expanded { IconKind::ExpandMore } else { IconKind::ChevronRight },
                        }
                        Tooltip {
                            class: "{lower}Expander-tooltip",
                            text: "No {lower} channels. Click '+' to add a {lower} channel.",
                            position: "bottom",
                            visible: expander_tooltip,
                        }
                    }
                }
                h3 { "{title}" }
            }
            span { style: "position: relative; display: flex",
                if show_add {
                    button {
                        class: "button-icon",
                        aria_label: "{add_label}",
                        disabled: !has_available,
                        onclick: move |_| state.add_channel(kind),
                        onmouseenter: move |_| state.hover.set(Some(Hover::Add(kind))),
                        onmouseleave: move |_| state.hover.set(None),
                        Icon { kind: IconKind::Add }
                        Tooltip {
                            class: "add{name}-tooltip",
                            text: "No channels available",
                            position: "bottom",
                            visible: add_tooltip,
                        }
                    }
                }
            }
        }
    }
}
