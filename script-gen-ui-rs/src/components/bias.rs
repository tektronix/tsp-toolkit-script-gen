use dioxus::prelude::*;

use crate::components::channel_card::{
    card_style, device_options, header_style, ChannelHeader, DeviceIdDropdown,
    MeasureFunctionDropdown, MeasureRangeDropdown, SenseModeDropdown, SourceFunctionToggle,
    SourceLimitInputs, SourceRangeDropdown,
};
use crate::components::controls::InputPlain;
use crate::model::{BiasChannel, Device};

#[component]
pub fn BiasCard(
    channel: BiasChannel,
    devices: Vec<Device>,
    color: String,
    is_active: bool,
    expanded: bool,
    on_toggle: EventHandler<()>,
    on_activate: EventHandler<()>,
    on_change: EventHandler<BiasChannel>,
    on_delete: EventHandler<String>,
    on_device_change: EventHandler<(String, String)>,
) -> Element {
    let attrs = &channel.common_chan_attributes;
    let (options, device_valid) = device_options(&devices, &attrs.device_id);
    let disabled = !device_valid;
    let device_id = attrs.device_id.clone();

    let attrs_changed = EventHandler::new({
        let channel = channel.clone();
        move |a| {
            let mut c = channel.clone();
            c.common_chan_attributes = a;
            on_change.call(c);
        }
    });
    let bias_changed = {
        let channel = channel.clone();
        move |v| {
            let mut c = channel.clone();
            c.bias.value = v;
            on_change.call(c);
        }
    };

    rsx! {
        div {
            class: "component-box",
            class: if is_active { "active" },
            aria_label: "Bias Component",
            style: "{card_style(is_active, &color)}",
            onclick: move |_| on_activate.call(()),
            ChannelHeader {
                chan_name: attrs.chan_name.clone(),
                expanded,
                expander_label: "biasExpander",
                delete_label: "Delete Bias",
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
                    div {
                        InputPlain {
                            automation_id: "SourceValue",
                            label: "Source Value",
                            unit: channel.bias.unit.clone().unwrap_or_default(),
                            value: channel.bias.value,
                            disabled,
                            on_change: bias_changed,
                        }
                    }
                    SourceFunctionToggle { attrs: attrs.clone(), disabled, on_change: attrs_changed }
                    SourceRangeDropdown { attrs: attrs.clone(), disabled, on_change: attrs_changed }
                    MeasureFunctionDropdown { attrs: attrs.clone(), disabled, on_change: attrs_changed }
                    MeasureRangeDropdown { attrs: attrs.clone(), disabled, on_change: attrs_changed }
                    SenseModeDropdown { attrs: attrs.clone(), disabled, on_change: attrs_changed }
                    SourceLimitInputs { attrs: attrs.clone(), disabled, on_change: attrs_changed }
                }
            }
        }
    }
}
