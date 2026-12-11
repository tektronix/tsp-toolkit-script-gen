use std::sync::atomic::{AtomicUsize, Ordering};

use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;

use super::dom::scroll_nearest;
use crate::model::{resolve_channel_device, CommonChanAttributes, Device, DeviceIdentity};

/// One entry in a channel's device selector.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelOption {
    /// Unique key for the option within its dropdown.
    pub value: String,
    pub is_valid: bool,
    pub identity: DeviceIdentity,
    /// `"<address> (<model>)"`, with an `— invalid` suffix for an unusable selection.
    pub label: String,
}

impl ChannelOption {
    /// The address part of the label.
    #[must_use]
    pub fn id_text(&self) -> &str {
        self.label.split_once(' ').map_or(&self.label, |(id, _)| id)
    }

    /// The model part of the label.
    #[must_use]
    pub fn detail_text(&self) -> &str {
        self.label.split_once(' ').map_or("", |(_, detail)| detail)
    }
}

/// Devices offered in a channel's ID dropdown and the one currently selected.
/// Equivalent of `channelDeviceOptions` in the Angular UI: valid devices that
/// are free (or owned by this channel) and whose address/model pair is unique.
/// When the channel's own device cannot be resolved, an invalid placeholder
/// option is prepended so the selection is still visible.
#[must_use]
pub fn channel_device_options(
    attrs: &CommonChanAttributes,
    devices: &[Device],
) -> (Vec<ChannelOption>, ChannelOption) {
    let current = resolve_channel_device(attrs, devices).ok();
    let is_unique = |device: &Device| {
        devices
            .iter()
            .filter(|d| d.id() == device.id() && d.model == device.model)
            .count()
            == 1
    };
    let mut options: Vec<ChannelOption> = devices
        .iter()
        .filter(|d| d.is_valid && (!d.in_use || Some(*d) == current) && is_unique(d))
        .map(|d| ChannelOption {
            value: format!("{},{}", d.id(), d.model),
            is_valid: true,
            identity: DeviceIdentity {
                device_id: d.id().to_string(),
                device_model: d.model.clone(),
            },
            label: format!("{} ({})", d.id(), d.model),
        })
        .collect();

    let identity = attrs.device_identity();
    let selected = current
        .and_then(|_| options.iter().find(|o| o.identity == identity).cloned())
        .unwrap_or_else(|| {
            let model = if attrs.device_model.is_empty() {
                "model missing"
            } else {
                &attrs.device_model
            };
            let invalid = ChannelOption {
                value: format!("{},{},invalid", attrs.device_id, attrs.device_model),
                is_valid: false,
                identity,
                label: format!("{} ({model}) — invalid", attrs.device_id),
            };
            options.insert(0, invalid.clone());
            invalid
        });
    (options, selected)
}

static NEXT_INSTANCE_ID: AtomicUsize = AtomicUsize::new(0);

/// Device selector for a channel: a combobox-style button that opens a listbox
/// showing each device's address and model. Keyboard: arrows move, Home/End
/// jump, Enter/Space select, Escape/Tab close.
#[component]
pub fn ChannelDropdown(
    label: String,
    automation_id: String,
    selected: ChannelOption,
    options: Vec<ChannelOption>,
    on_change: EventHandler<ChannelOption>,
) -> Element {
    let instance_id = use_hook(|| NEXT_INSTANCE_ID.fetch_add(1, Ordering::Relaxed));
    let id_prefix = format!("channel-dropdown-instance-{instance_id}");
    let label_automation_id = format!("ID-{instance_id}");
    let dropdown_automation_id = format!("{automation_id}-{instance_id}");
    let is_open = use_signal(|| false);
    let active_index = use_signal(|| 0usize);

    let open = *is_open.read();
    let active = *active_index.read();
    let last = options.len().saturating_sub(1);
    let selected_index = options.iter().position(|o| o.value == selected.value);

    let option_id = {
        let prefix = id_prefix.clone();
        move |i: usize| format!("{prefix}-option-{i}")
    };
    let scroll_active = {
        let option_id = option_id.clone();
        move |i: usize| {
            let id = option_id(i);
            spawn(async move {
                TimeoutFuture::new(0).await;
                scroll_nearest(&id);
            });
        }
    };
    // Signals are `Copy`; re-binding them inside keeps these closures `Fn`.
    let set_active = {
        let scroll_active = scroll_active.clone();
        move |i: usize| {
            let mut active_index = active_index;
            active_index.set(i);
            scroll_active(i);
        }
    };
    let open_list = {
        let scroll_active = scroll_active.clone();
        move || {
            let (mut is_open, mut active_index) = (is_open, active_index);
            let start = selected_index.unwrap_or(0);
            active_index.set(start);
            is_open.set(true);
            scroll_active(start);
        }
    };
    let close_list = move || {
        let mut is_open = is_open;
        is_open.set(false);
    };
    let select_option = {
        let selected_value = selected.value.clone();
        move |option: &ChannelOption| {
            close_list();
            if option.value != selected_value {
                on_change.call(option.clone());
            }
        }
    };

    let on_keydown = {
        let options = options.clone();
        let select_option = select_option.clone();
        let open_list = open_list.clone();
        move |evt: KeyboardEvent| {
            let key = evt.key();
            let opened = *is_open.peek();
            match key {
                Key::ArrowDown | Key::ArrowUp => {
                    evt.prevent_default();
                    if !opened {
                        open_list();
                        return;
                    }
                    let current = *active_index.peek();
                    let next = if key == Key::ArrowDown {
                        (current + 1).min(last)
                    } else {
                        current.saturating_sub(1)
                    };
                    set_active(next);
                }
                Key::Home | Key::End if opened => {
                    evt.prevent_default();
                    set_active(if key == Key::Home { 0 } else { last });
                }
                _ if key == Key::Enter || key == Key::Character(" ".into()) => {
                    evt.prevent_default();
                    if opened {
                        match options.get(*active_index.peek()) {
                            Some(option) => select_option(option),
                            None => close_list(),
                        }
                    } else {
                        open_list();
                    }
                }
                Key::Escape if opened => {
                    evt.prevent_default();
                    close_list();
                }
                Key::Tab => close_list(),
                _ => {}
            }
        }
    };

    let tooltip = if open {
        None
    } else {
        Some(format!(
            "{}\u{a0}\u{a0}{}",
            selected.id_text(),
            selected.detail_text()
        ))
    };
    let active_descendant = if open && active < options.len() {
        Some(option_id(active))
    } else {
        None
    };

    rsx! {
        div { class: "channel-dropdown",
            span {
                class: "dropdown-label",
                id: "{id_prefix}-label",
                "data-automation-id": "{label_automation_id}",
                "{label}"
            }
            div {
                class: "select-wrapper",
                // Clicking an option keeps focus on the trigger (see onmousedown
                // below), so focus leaving the wrapper means the user moved on.
                onfocusout: move |_| close_list(),
                button {
                    r#type: "button",
                    id: "{id_prefix}-trigger",
                    class: "select-trigger",
                    class: if !selected.is_valid { "invalid-select" },
                    role: "combobox",
                    aria_haspopup: "listbox",
                    aria_controls: if open { "{id_prefix}-list" },
                    aria_labelledby: "{id_prefix}-label",
                    aria_activedescendant: active_descendant,
                    aria_expanded: open,
                    "data-automation-id": "{dropdown_automation_id}",
                    title: tooltip,
                    onclick: move |_| if *is_open.peek() { close_list() } else { open_list() },
                    onkeydown: on_keydown,
                    span { class: "selected-text",
                        span { class: "option-id", "{selected.id_text()}" }
                        span { class: "option-detail", "{selected.detail_text()}" }
                    }
                    span { class: "select-arrow", aria_hidden: true }
                }
                if open {
                    ul {
                        id: "{id_prefix}-list",
                        class: "options-list",
                        role: "listbox",
                        aria_labelledby: "{id_prefix}-label",
                        for (i, option) in options.iter().enumerate() {
                            li {
                                key: "{option.value}",
                                id: "{option_id(i)}",
                                class: "option",
                                class: if !option.is_valid { "invalid-option" },
                                class: if i == active { "active" },
                                class: if option.value == selected.value { "chosen" },
                                role: "option",
                                tabindex: "-1",
                                aria_selected: option.value == selected.value,
                                onmousedown: move |evt: MouseEvent| evt.prevent_default(),
                                onmouseenter: move |_| {
                                    let mut active_index = active_index;
                                    active_index.set(i);
                                },
                                onclick: {
                                    let option = option.clone();
                                    let select_option = select_option.clone();
                                    move |_| select_option(&option)
                                },
                                span { class: "option-id", "{option.id_text()}" }
                                span { class: "option-detail", "{option.detail_text()}" }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::channel_device_options;
    use crate::model::channel::ChannelRange;
    use crate::model::device::DeviceType;
    use crate::model::parameters::ParameterString;
    use crate::model::{CommonChanAttributes, Device};

    fn device(id: &str, model: &str, in_use: bool, is_valid: bool) -> Device {
        Device {
            node_id: "localnode".into(),
            slot_id: "1".into(),
            chan_num: 1,
            id: id.into(),
            model: model.into(),
            kind: DeviceType::Smu,
            in_use,
            is_valid,
            fw_version: String::new(),
        }
    }

    fn attrs(id: &str, model: &str) -> CommonChanAttributes {
        let param = |v: &str| ParameterString {
            id: String::new(),
            value: v.into(),
            range: vec![],
        };
        CommonChanAttributes {
            uuid: "u".into(),
            chan_name: "smu1".into(),
            source_function: param("Voltage"),
            meas_function: param("Current"),
            source_range: ChannelRange {
                range: vec![],
                value: String::new(),
            },
            meas_range: ChannelRange {
                range: vec![],
                value: String::new(),
            },
            source_limiti: None,
            source_limitv: None,
            sense_mode: None,
            device_id: id.into(),
            device_model: model.into(),
        }
    }

    #[test]
    fn same_address_on_different_nodes_is_distinguished_by_model() {
        let devices = vec![
            device("slot[1].smu[1]", "MSMU60-2", true, true),
            device("slot[1].smu[1]", "MSMU200-2", false, true),
        ];
        let (options, selected) =
            channel_device_options(&attrs("slot[1].smu[1]", "MSMU60-2"), &devices);
        assert_eq!(options.len(), 2);
        assert!(selected.is_valid);
        assert_eq!(selected.label, "slot[1].smu[1] (MSMU60-2)");
        assert_eq!(selected.id_text(), "slot[1].smu[1]");
        assert_eq!(selected.detail_text(), "(MSMU60-2)");
    }

    #[test]
    fn unresolvable_selection_becomes_invalid_placeholder() {
        let devices = vec![device("slot[2].smu[1]", "MSMU60-2", false, true)];
        let (options, selected) = channel_device_options(&attrs("slot[1].smu[1]", ""), &devices);
        assert!(!selected.is_valid);
        assert_eq!(options[0], selected);
        assert_eq!(selected.label, "slot[1].smu[1] (model missing) — invalid");
        assert_eq!(options.len(), 2);
    }

    #[test]
    fn in_use_and_invalid_devices_are_hidden() {
        let devices = vec![
            device("a", "M", false, true),
            device("b", "M", true, true),
            device("c", "M", false, false),
        ];
        let (options, _) = channel_device_options(&attrs("a", "M"), &devices);
        let ids: Vec<&str> = options
            .iter()
            .map(|o| o.identity.device_id.as_str())
            .collect();
        assert_eq!(ids, ["a"]);
    }
}
