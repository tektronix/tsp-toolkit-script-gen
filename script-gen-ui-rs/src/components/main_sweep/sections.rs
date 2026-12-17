use dioxus::prelude::*;

use super::section::SectionHeader;
use super::state::{card_id, ChannelKind, MainState};
use crate::components::bias::BiasCard;
use crate::components::controls::{automation_id, InputNumeric};
use crate::components::list::{ListPopup, NamedList};
use crate::components::step::StepCard;
use crate::components::sweep::SweepCard;
use crate::model::{DeviceIdentity, DeviceIdentityChange, SweepConfig};

#[component]
pub fn BiasSection(config: SweepConfig, has_available: bool) -> Element {
    let mut state = use_context::<MainState>();
    let expanded = state.is_section_expanded(ChannelKind::Bias);

    rsx! {
        SectionHeader {
            kind: ChannelKind::Bias,
            title: "Bias",
            has_channels: !config.bias_channels.is_empty(),
            has_available,
            show_add: true,
            expanded,
        }
        if expanded {
            div {
                for (i, channel) in config.bias_channels.iter().enumerate() {
                    {
                        let uuid = channel.common_chan_attributes.uuid.clone();
                        let (u1, u2) = (uuid.clone(), uuid.clone());
                        rsx! {
                            div { key: "{uuid}", id: "{card_id(&uuid)}",
                                BiasCard {
                                    channel: channel.clone(),
                                    devices: config.device_list.clone(),
                                    color: state.color(&uuid),
                                    is_active: state.is_active(ChannelKind::Bias, i),
                                    expanded: state.is_channel_expanded(&uuid),
                                    on_toggle: move |()| state.toggle_channel(&u1),
                                    on_activate: move |()| state.activate(ChannelKind::Bias, i, &u2),
                                    on_change: move |updated: crate::model::BiasChannel| state.evaluate(|c| {
                                        let identity = updated.common_chan_attributes.device_identity();
                                        if let Some(slot) = c.bias_channels.iter_mut().find(|b| {
                                            b.common_chan_attributes.matches_device(&identity)
                                        }) {
                                            *slot = updated;
                                        }
                                    }),
                                    on_delete: move |id: DeviceIdentity| state.remove_channel(ChannelKind::Bias, &id),
                                    on_device_change: move |change: DeviceIdentityChange| {
                                        state.change_device(ChannelKind::Bias, &change);
                                    },
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn StepSection(config: SweepConfig, has_available: bool) -> Element {
    let mut state = use_context::<MainState>();
    let expanded = state.is_section_expanded(ChannelKind::Step);

    rsx! {
        SectionHeader {
            kind: ChannelKind::Step,
            title: "Step",
            has_channels: !config.step_channels.is_empty(),
            has_available,
            // Only one step channel is allowed.
            show_add: config.step_channels.is_empty(),
            expanded,
        }
        if expanded {
            div {
                for (i, channel) in config.step_channels.iter().enumerate() {
                    {
                        let uuid = channel.start_stop_channel.common_chan_attributes.uuid.clone();
                        let (u1, u2, u3, u4) = (uuid.clone(), uuid.clone(), uuid.clone(), uuid.clone());
                        rsx! {
                            div { key: "{uuid}", id: "{card_id(&uuid)}",
                                StepCard {
                                    channel: channel.clone(),
                                    globals: config.step_global_parameters.clone(),
                                    devices: config.device_list.clone(),
                                    color: state.color(&uuid),
                                    is_active: state.is_active(ChannelKind::Step, i),
                                    expanded: state.is_channel_expanded(&uuid),
                                    show_list: state.step_list_open.read().get(&uuid).copied().unwrap_or(false),
                                    list_position: state.step_list_positions.read().get(&uuid).copied(),
                                    on_toggle: move |()| state.toggle_channel(&u1),
                                    on_activate: move |()| state.activate(ChannelKind::Step, i, &u2),
                                    on_change: move |updated: crate::model::StepChannel| state.evaluate(|c| {
                                        let identity = updated.start_stop_channel.common_chan_attributes.device_identity();
                                        if let Some(slot) = c.step_channels.iter_mut().find(|s| {
                                            s.start_stop_channel.common_chan_attributes.matches_device(&identity)
                                        }) {
                                            *slot = updated;
                                        }
                                    }),
                                    on_globals_change: move |g| state.evaluate(|c| c.step_global_parameters = g),
                                    on_delete: move |id: DeviceIdentity| state.remove_channel(ChannelKind::Step, &id),
                                    on_device_change: move |change: DeviceIdentityChange| {
                                        state.change_device(ChannelKind::Step, &change);
                                    },
                                    on_show_list: move |open| {
                                        state.step_list_open.write().insert(u3.clone(), open);
                                    },
                                    on_list_position: move |pos| {
                                        state.step_list_positions.write().insert(u4.clone(), pos);
                                    },
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn SweepSection(config: SweepConfig, has_available: bool) -> Element {
    let mut state = use_context::<MainState>();
    let expanded = state.is_section_expanded(ChannelKind::Sweep);
    let is_list_sweep = config.sweep_global_parameters.list_sweep;
    let sweep_points = config.sweep_global_parameters.sweep_points.value;
    let show_list = *state.show_sweep_list.read();
    // Sweep-wide controls are only usable while every sweep channel has a
    // valid device (TSP-2075).
    let sweep_valid = config.has_valid_sweep_device();
    let edit_disabled = !is_list_sweep || !sweep_valid;

    let sweep_lists: Vec<NamedList> = config
        .sweep_channels
        .iter()
        .map(|s| {
            let attrs = &s.start_stop_channel.common_chan_attributes;
            NamedList {
                chan_name: attrs.chan_name.clone(),
                list: s.start_stop_channel.list.clone(),
                is_device_valid: config.resolve_channel_device(attrs).is_ok(),
            }
        })
        .collect();

    rsx! {
        SectionHeader {
            kind: ChannelKind::Sweep,
            title: "Sweep",
            has_channels: !config.sweep_channels.is_empty(),
            has_available,
            show_add: true,
            expanded,
        }
        if expanded {
            div { class: "input-group",
                div { class: "numeric-control",
                    InputNumeric {
                        label: "Number of Points",
                        automation_id: "SweepPoints",
                        value: f64::from(sweep_points),
                        disabled: !sweep_valid,
                        on_change: move |v: f64| state.evaluate(|c| {
                            c.sweep_global_parameters.sweep_points.value = v as i32;
                        }),
                    }
                }
                div { class: "checkbox",
                    div { style: "display: inline-flex",
                        input {
                            r#type: "checkbox",
                            id: "isListSweep",
                            aria_label: "listSweep",
                            checked: is_list_sweep,
                            disabled: !sweep_valid,
                            onchange: move |evt: FormEvent| state.evaluate(|c| {
                                c.sweep_global_parameters.list_sweep = evt.checked();
                            }),
                        }
                        label {
                            style: "margin-top: auto; margin-left: 3px; margin-bottom: 1vh",
                            "List"
                        }
                    }
                    div { style: "margin-top: auto; margin-bottom: 0.5vh",
                        button {
                            class: "timing",
                            class: if show_list { "sweepList-open" },
                            aria_label: "{automation_id(\"EditSweepList\", edit_disabled)}",
                            disabled: edit_disabled,
                            onclick: move |_| state.show_sweep_list.set(true),
                            "Edit"
                        }
                        if show_list {
                            ListPopup {
                                lists: sweep_lists.clone(),
                                points_or_steps: sweep_points,
                                points_editable: sweep_valid,
                                initial_position: *state.sweep_list_position.read(),
                                on_position_change: move |pos| state.sweep_list_position.set(Some(pos)),
                                on_close: move |()| state.show_sweep_list.set(false),
                                on_lists_change: move |lists: Vec<NamedList>| state.evaluate(|c| {
                                    for incoming in lists {
                                        if let Some(sweep) = c.sweep_channels.iter_mut().find(|s| {
                                            s.start_stop_channel.common_chan_attributes.chan_name
                                                == incoming.chan_name
                                        }) {
                                            sweep.start_stop_channel.list = incoming.list;
                                        }
                                    }
                                }),
                                on_points_change: move |v: i32| state.evaluate(|c| {
                                    c.sweep_global_parameters.sweep_points.value = v;
                                }),
                            }
                        }
                    }
                }
            }
            for (i, channel) in config.sweep_channels.iter().enumerate() {
                {
                    let uuid = channel.start_stop_channel.common_chan_attributes.uuid.clone();
                    let (u1, u2) = (uuid.clone(), uuid.clone());
                    rsx! {
                        div { key: "{uuid}", id: "{card_id(&uuid)}",
                            SweepCard {
                                channel: channel.clone(),
                                devices: config.device_list.clone(),
                                is_list_sweep,
                                color: state.color(&uuid),
                                is_active: state.is_active(ChannelKind::Sweep, i),
                                expanded: state.is_channel_expanded(&uuid),
                                on_toggle: move |()| state.toggle_channel(&u1),
                                on_activate: move |()| state.activate(ChannelKind::Sweep, i, &u2),
                                on_change: move |updated: crate::model::SweepChannel| state.evaluate(|c| {
                                    let identity = updated.start_stop_channel.common_chan_attributes.device_identity();
                                    if let Some(slot) = c.sweep_channels.iter_mut().find(|s| {
                                        s.start_stop_channel.common_chan_attributes.matches_device(&identity)
                                    }) {
                                        *slot = updated;
                                    }
                                }),
                                on_delete: move |id: DeviceIdentity| state.remove_channel(ChannelKind::Sweep, &id),
                                on_device_change: move |change: DeviceIdentityChange| {
                                    state.change_device(ChannelKind::Sweep, &change);
                                },
                            }
                        }
                    }
                }
            }
        }
    }
}
