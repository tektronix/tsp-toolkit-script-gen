//! Pieces shared by the bias, step and sweep channel cards.

use dioxus::prelude::*;

use crate::components::controls::{
    channel_device_options, ChannelDropdown, ChannelOption, Dropdown, Icon, IconKind, InputPlain,
    InputToggle,
};
use crate::model::{CommonChanAttributes, Device, DeviceIdentityChange};

/// Devices offered in a channel's ID dropdown plus the current selection.
/// The selection is only valid when its address/model pair resolves to a
/// single valid device in the connected system.
#[must_use]
pub fn device_options(
    devices: &[Device],
    attrs: &CommonChanAttributes,
) -> (Vec<ChannelOption>, ChannelOption) {
    channel_device_options(attrs, devices)
}

/// Background shared by a channel's form card and its plot card.
///
/// v0.1.6 highlighted the active card with
/// `--vscode-activityErrorBadge-foreground`, which some themes define as pure
/// white; release/v0.1.7 (#159) swapped that for `--vscode-editor-background`,
/// which is also what the inactive cards show through, so the highlight
/// vanished. The list hover colour is defined by every theme and always reads
/// as a subtle lift over the editor background.
#[must_use]
pub fn card_background(is_active: bool) -> &'static str {
    if is_active {
        "var(--vscode-list-hoverBackground)"
    } else {
        "var(--vscode-editor-background)"
    }
}

/// Inline style for a card and its header, mirroring the Angular bindings.
#[must_use]
pub fn card_style(is_active: bool, color: &str) -> String {
    let background = card_background(is_active);
    if is_active {
        format!("border: 1px solid {color}; background-color: {background};")
    } else {
        format!("background-color: {background};")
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

/// The channel's device selector. Emits the old and new device identity when
/// the user picks a different, valid device; picking the invalid placeholder
/// does nothing.
#[component]
pub fn DeviceIdDropdown(
    attrs: CommonChanAttributes,
    automation_prefix: String,
    options: Vec<ChannelOption>,
    selected: ChannelOption,
    on_change: EventHandler<DeviceIdentityChange>,
) -> Element {
    let old = attrs.device_identity();
    rsx! {
        div {
            ChannelDropdown {
                label: "ID",
                automation_id: automation_prefix,
                selected,
                options,
                on_change: move |option: ChannelOption| {
                    if option.is_valid {
                        on_change.call(DeviceIdentityChange {
                            old: old.clone(),
                            new: option.identity,
                        });
                    }
                },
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
