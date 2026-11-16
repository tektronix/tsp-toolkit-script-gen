//! Pieces shared by the bias, step and sweep channel cards.

use dioxus::prelude::*;

use crate::components::controls::{
    ChannelDropdown, ChannelOption, Dropdown, Icon, IconKind, InputPlain, InputToggle,
};
use crate::model::{CommonChanAttributes, Device};

/// Devices offered in a channel's ID dropdown: those not in use plus the one
/// the channel already owns. Returns the options and whether the selection is
/// valid for the connected system.
#[must_use]
pub fn device_options(devices: &[Device], current_id: &str) -> (Vec<ChannelOption>, bool) {
    let options: Vec<ChannelOption> = devices
        .iter()
        .filter(|d| !d.in_use || d.id() == current_id)
        .map(|d| ChannelOption {
            value: d.id().to_string(),
            is_valid: d.is_valid,
        })
        .collect();
    let selected_valid = options
        .iter()
        .find(|o| o.value == current_id)
        .is_some_and(|o| o.is_valid);
    (options, selected_valid)
}

/// Inline style for a card and its header, mirroring the Angular bindings.
#[must_use]
pub fn card_style(is_active: bool, color: &str) -> String {
    if is_active {
        format!("border: 1px solid {color}; background-color: var(--vscode-activityErrorBadge-foreground);")
    } else {
        String::new()
    }
}

#[must_use]
pub fn header_style(device_valid: bool, is_active: bool) -> &'static str {
    if !device_valid {
        "background-color: var(--vscode-editorOverviewRuler-errorForeground);"
    } else if is_active {
        "background-color: var(--vscode-activityBar-background);"
    } else {
        "background-color: transparent;"
    }
}

#[component]
pub fn ChannelHeader(
    chan_name: String,
    expanded: bool,
    expander_label: String,
    delete_label: String,
    style: String,
    on_toggle: EventHandler<()>,
    on_delete: EventHandler<()>,
) -> Element {
    rsx! {
        div { class: "expander", style: "{style}",
            div { style: "display: flex",
                button { class: "h3-button", aria_label: "{expander_label}",
                    Icon {
                        kind: if expanded { IconKind::ExpandMore } else { IconKind::ChevronRight },
                        class: "h3",
                        aria_label: expander_label.clone(),
                        // No stop_propagation: the click must also bubble to the card
                        // so it becomes the active channel, as in the Angular app.
                        onclick: move |_: MouseEvent| on_toggle.call(()),
                    }
                }
                h3 {
                    tabindex: "0",
                    onclick: move |_| on_toggle.call(()),
                    onkeydown: move |evt: KeyboardEvent| {
                        if evt.key() == Key::Enter || evt.key() == Key::Character(" ".into()) {
                            on_toggle.call(());
                        }
                    },
                    "{chan_name}"
                }
            }
            button {
                class: "delete-button-icon",
                aria_label: "{delete_label}",
                onclick: move |evt: MouseEvent| {
                    evt.stop_propagation();
                    on_delete.call(());
                },
                Icon { kind: IconKind::Delete }
            }
        }
    }
}

#[component]
pub fn DeviceIdDropdown(
    options: Vec<ChannelOption>,
    selected: String,
    on_change: EventHandler<String>,
) -> Element {
    rsx! {
        div {
            ChannelDropdown {
                label: "ID",
                automation_id: "Id",
                selected,
                options,
                on_change,
            }
        }
    }
}

#[component]
pub fn SourceFunctionToggle(
    attrs: CommonChanAttributes,
    disabled: bool,
    on_change: EventHandler<CommonChanAttributes>,
) -> Element {
    let a = attrs.clone();
    rsx! {
        div {
            InputToggle {
                automation_id: "SourceFunction",
                label: "Source Function",
                options: attrs.source_function.range.clone(),
                selected: attrs.source_function.value.clone(),
                disabled,
                on_change: move |v| {
                    let mut a = a.clone();
                    a.source_function.value = v;
                    on_change.call(a);
                },
            }
        }
    }
}

#[component]
pub fn SourceRangeDropdown(
    attrs: CommonChanAttributes,
    disabled: bool,
    on_change: EventHandler<CommonChanAttributes>,
) -> Element {
    let a = attrs.clone();
    rsx! {
        div {
            Dropdown {
                automation_id: "SourceRange",
                label: "Source Range",
                selected: attrs.source_range.value.clone(),
                options: attrs.source_range.range.clone(),
                disabled,
                on_change: move |v| {
                    let mut a = a.clone();
                    a.source_range.value = v;
                    on_change.call(a);
                },
            }
        }
    }
}

#[component]
pub fn MeasureFunctionDropdown(
    attrs: CommonChanAttributes,
    disabled: bool,
    on_change: EventHandler<CommonChanAttributes>,
) -> Element {
    let a = attrs.clone();
    rsx! {
        div {
            Dropdown {
                automation_id: "MeasureFunction",
                label: "Measure Function",
                selected: attrs.meas_function.value.clone(),
                options: attrs.meas_function.range.clone(),
                disabled,
                on_change: move |v| {
                    let mut a = a.clone();
                    a.meas_function.value = v;
                    on_change.call(a);
                },
            }
        }
    }
}

#[component]
pub fn MeasureRangeDropdown(
    attrs: CommonChanAttributes,
    disabled: bool,
    on_change: EventHandler<CommonChanAttributes>,
) -> Element {
    let a = attrs.clone();
    rsx! {
        div {
            Dropdown {
                automation_id: "MeasureRange",
                label: "Measure Range",
                selected: attrs.meas_range.value.clone(),
                options: attrs.meas_range.range.clone(),
                disabled,
                on_change: move |v| {
                    let mut a = a.clone();
                    a.meas_range.value = v;
                    on_change.call(a);
                },
            }
        }
    }
}

#[component]
pub fn SenseModeDropdown(
    attrs: CommonChanAttributes,
    disabled: bool,
    on_change: EventHandler<CommonChanAttributes>,
) -> Element {
    let a = attrs.clone();
    rsx! {
        if let Some(sense) = attrs.sense_mode.as_ref() {
            div {
                Dropdown {
                    automation_id: "SenseMode",
                    label: "Sense Mode",
                    selected: sense.value.clone(),
                    options: sense.range.clone(),
                    disabled,
                    on_change: move |v| {
                        let mut a = a.clone();
                        if let Some(s) = a.sense_mode.as_mut() {
                            s.value = v;
                        }
                        on_change.call(a);
                    },
                }
            }
        }
    }
}

/// Source Limit I for voltage sources, Source Limit V for current sources.
#[component]
pub fn SourceLimitInputs(
    attrs: CommonChanAttributes,
    disabled: bool,
    on_change: EventHandler<CommonChanAttributes>,
) -> Element {
    let a_i = attrs.clone();
    let a_v = attrs.clone();
    rsx! {
        div {
            if let Some(limit) = attrs.source_limiti.as_ref().filter(|_| attrs.is_voltage_source()) {
                InputPlain {
                    automation_id: "SourceLimitI",
                    label: "Source Limit I",
                    unit: limit.unit.clone().unwrap_or_default(),
                    value: limit.value,
                    disabled,
                    on_change: move |v| {
                        let mut a = a_i.clone();
                        if let Some(l) = a.source_limiti.as_mut() {
                            l.value = v;
                        }
                        on_change.call(a);
                    },
                }
            }
            if let Some(limit) = attrs.source_limitv.as_ref().filter(|_| attrs.is_current_source()) {
                InputPlain {
                    automation_id: "SourceLimitV",
                    label: "Source Limit V",
                    unit: limit.unit.clone().unwrap_or_default(),
                    value: limit.value,
                    disabled,
                    on_change: move |v| {
                        let mut a = a_v.clone();
                        if let Some(l) = a.source_limitv.as_mut() {
                            l.value = v;
                        }
                        on_change.call(a);
                    },
                }
            }
        }
    }
}
