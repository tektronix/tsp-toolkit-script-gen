use dioxus::prelude::*;

use crate::components::channel_card::{
    card_style, device_options, header_style, ChannelHeader, DeviceIdDropdown,
    MeasureFunctionDropdown, MeasureRangeDropdown, SenseModeDropdown, SourceFunctionToggle,
    SourceLimitInputs, SourceRangeDropdown,
};
use crate::components::controls::{automation_id, InputNumeric, InputPlain, InputToggle};
use crate::components::draggable::Position;
use crate::components::list::{ListPopup, NamedList};
use crate::model::{Device, StepChannel, StepGlobalParameters};

#[component]
pub fn StepCard(
    channel: StepChannel,
    globals: StepGlobalParameters,
    devices: Vec<Device>,
    color: String,
    is_active: bool,
    expanded: bool,
    show_list: bool,
    list_position: Option<Position>,
    on_toggle: EventHandler<()>,
    on_activate: EventHandler<()>,
    on_change: EventHandler<StepChannel>,
    on_globals_change: EventHandler<StepGlobalParameters>,
    on_delete: EventHandler<String>,
    on_device_change: EventHandler<(String, String)>,
    on_show_list: EventHandler<bool>,
    on_list_position: EventHandler<Position>,
) -> Element {
    let ssc = &channel.start_stop_channel;
    let attrs = &ssc.common_chan_attributes;
    let (options, device_valid) = device_options(&devices, &attrs.device_id);
    let disabled = !device_valid;
    let list_step = globals.list_step;
    let device_id = attrs.device_id.clone();

    let attrs_changed = EventHandler::new({
        let channel = channel.clone();
        move |a| {
            let mut c = channel.clone();
            c.start_stop_channel.common_chan_attributes = a;
            on_change.call(c);
        }
    });

    macro_rules! channel_update {
        (|$c:ident, $v:ident $(: $t:ty)?| $body:expr) => {{
            let channel = channel.clone();
            move |$v $(: $t)?| {
                let mut $c = channel.clone();
                $body;
                on_change.call($c);
            }
        }};
    }
    macro_rules! globals_update {
        (|$g:ident, $v:ident $(: $t:ty)?| $body:expr) => {{
            let globals = globals.clone();
            move |$v $(: $t)?| {
                let mut $g = globals.clone();
                $body;
                on_globals_change.call($g);
            }
        }};
    }

    let edit_disabled = disabled || !list_step;
    let step_lists = vec![NamedList {
        chan_name: attrs.chan_name.clone(),
        list: ssc.list.clone(),
        is_device_valid: device_valid,
    }];

    rsx! {
        div {
            class: "component-box",
            class: if is_active { "active" },
            aria_label: "Step Component",
            style: "{card_style(is_active, &color)}",
            onclick: move |_| on_activate.call(()),
            ChannelHeader {
                chan_name: attrs.chan_name.clone(),
                expanded,
                expander_label: "stepExpander",
                delete_label: "Delete Step",
                style: header_style(device_valid, is_active),
                on_toggle,
                on_delete: {
                    let id = device_id.clone();
                    move |()| on_delete.call(id.clone())
                },
            }
            if expanded {
                div { class: "input-group",
                    DeviceIdDropdown {
                        options,
                        selected: device_id.clone(),
                        on_change: {
                            let old = device_id.clone();
                            move |new: String| on_device_change.call((old.clone(), new))
                        },
                    }
                    div { class: "numeric-control",
                        InputNumeric {
                            automation_id: "StepPoints",
                            label: "Number of Steps",
                            value: f64::from(globals.step_points.value),
                            disabled,
                            on_change: globals_update!(|g, v: f64| g.step_points.value = v as i32),
                        }
                    }
                    div {
                        InputPlain {
                            automation_id: "StepToSweepDelay",
                            label: "Step-to-Sweep Delay",
                            unit: globals.step_to_sweep_delay.unit.clone().unwrap_or_default(),
                            value: globals.step_to_sweep_delay.value,
                            disabled,
                            on_change: globals_update!(|g, v: f64| g.step_to_sweep_delay.value = v),
                        }
                    }
                    div { class: "step-start-stop-container",
                        InputPlain {
                            automation_id: "StepStart",
                            label: "Start",
                            unit: ssc.start.unit.clone().unwrap_or_default(),
                            value: ssc.start.value,
                            disabled: disabled || list_step,
                            on_change: channel_update!(|c, v: f64| c.start_stop_channel.start.value = v),
                        }
                        InputPlain {
                            automation_id: "StepStop",
                            label: "Stop",
                            unit: ssc.stop.unit.clone().unwrap_or_default(),
                            value: ssc.stop.value,
                            disabled: disabled || list_step,
                            on_change: channel_update!(|c, v: f64| c.start_stop_channel.stop.value = v),
                        }
                    }
                    SourceFunctionToggle { attrs: attrs.clone(), disabled, on_change: attrs_changed }
                    SourceRangeDropdown { attrs: attrs.clone(), disabled, on_change: attrs_changed }
                    MeasureFunctionDropdown { attrs: attrs.clone(), disabled, on_change: attrs_changed }
                    MeasureRangeDropdown { attrs: attrs.clone(), disabled, on_change: attrs_changed }
                    div {
                        InputToggle {
                            automation_id: "style",
                            label: "Style",
                            options: ssc.style.range.clone(),
                            selected: ssc.style.value.clone(),
                            disabled: disabled || list_step,
                            on_change: channel_update!(|c, v: String| c.start_stop_channel.style.value = v),
                        }
                    }
                    div { class: "checkbox",
                        div { style: "display: inline-flex; margin-top: auto; margin-bottom: -0.3vh",
                            input {
                                r#type: "checkbox",
                                aria_label: "listStep",
                                checked: list_step,
                                disabled,
                                onchange: globals_update!(|g, evt: FormEvent| g.list_step = evt.checked()),
                            }
                            label {
                                style: "margin-left: 3px; margin-top: auto; margin-bottom: auto",
                                "List"
                            }
                        }
                        div { style: "margin-top: auto; margin-bottom: 0.5vh; margin-left: 3vh",
                            button {
                                class: "timing",
                                class: if show_list { "stepList-open" },
                                aria_label: "{automation_id(\"EditStepList\", edit_disabled)}",
                                disabled: edit_disabled,
                                onclick: move |_| on_show_list.call(true),
                                "Edit"
                            }
                            if show_list {
                                ListPopup {
                                    lists: step_lists.clone(),
                                    points_or_steps: globals.step_points.value,
                                    points_editable: device_valid,
                                    initial_position: list_position,
                                    on_position_change: on_list_position,
                                    on_close: move |()| on_show_list.call(false),
                                    on_lists_change: channel_update!(|c, lists: Vec<NamedList>| {
                                        if let Some(first) = lists.into_iter().next() {
                                            c.start_stop_channel.list = first.list;
                                        }
                                    }),
                                    on_points_change: globals_update!(|g, v: i32| g.step_points.value = v),
                                }
                            }
                        }
                    }
                    SenseModeDropdown { attrs: attrs.clone(), disabled, on_change: attrs_changed }
                    SourceLimitInputs { attrs: attrs.clone(), disabled, on_change: attrs_changed }
                }
            }
        }
    }
}
