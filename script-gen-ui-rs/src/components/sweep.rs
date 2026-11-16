use dioxus::prelude::*;

use crate::components::channel_card::{
    card_style, device_options, header_style, ChannelHeader, DeviceIdDropdown,
    MeasureFunctionDropdown, MeasureRangeDropdown, SenseModeDropdown, SourceFunctionToggle,
    SourceLimitInputs, SourceRangeDropdown,
};
use crate::components::controls::{InputPlain, InputToggle};
use crate::model::{Device, SweepChannel};

#[component]
pub fn SweepCard(
    channel: SweepChannel,
    devices: Vec<Device>,
    is_list_sweep: bool,
    color: String,
    is_active: bool,
    expanded: bool,
    on_toggle: EventHandler<()>,
    on_activate: EventHandler<()>,
    on_change: EventHandler<SweepChannel>,
    on_delete: EventHandler<String>,
    on_device_change: EventHandler<(String, String)>,
) -> Element {
    let ssc = &channel.start_stop_channel;
    let attrs = &ssc.common_chan_attributes;
    let (options, device_valid) = device_options(&devices, &attrs.device_id);
    let disabled = !device_valid;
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

    rsx! {
        div {
            class: "component-box",
            class: if is_active { "active" },
            aria_label: "Sweep Component",
            style: "{card_style(is_active, &color)}",
            onclick: move |_| on_activate.call(()),
            ChannelHeader {
                chan_name: attrs.chan_name.clone(),
                expanded,
                expander_label: "sweepExpander",
                delete_label: "Delete Sweep",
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
                    div { class: "step-start-stop-container",
                        InputPlain {
                            automation_id: "SweepStart",
                            label: "Start",
                            unit: ssc.start.unit.clone().unwrap_or_default(),
                            value: ssc.start.value,
                            disabled: disabled || is_list_sweep,
                            on_change: channel_update!(|c, v: f64| c.start_stop_channel.start.value = v),
                        }
                        InputPlain {
                            automation_id: "SweepStop",
                            label: "Stop",
                            unit: ssc.stop.unit.clone().unwrap_or_default(),
                            value: ssc.stop.value,
                            disabled: disabled || is_list_sweep,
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
                            disabled: disabled || is_list_sweep,
                            on_change: channel_update!(|c, v: String| c.start_stop_channel.style.value = v),
                        }
                    }
                    SenseModeDropdown { attrs: attrs.clone(), disabled, on_change: attrs_changed }
                    SourceLimitInputs { attrs: attrs.clone(), disabled, on_change: attrs_changed }
                }
            }
        }
    }
}
