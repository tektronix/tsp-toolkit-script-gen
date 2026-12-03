//! Preview plots column, equivalent to `plot-container` and the three
//! `plot-bias` / `plot-step` / `plot-sweep` cards.

pub mod data;
pub mod svg;

use std::collections::HashMap;

use dioxus::prelude::*;

use crate::components::main_sweep::{Active, ChannelKind};
use crate::model::SweepConfig;
use data::{bias_trace, compute_x_axis, step_trace, sweep_trace, Trace, XAxis};
use svg::StepPlot;

/// DOM id of a plot card, used for scroll-into-view.
#[must_use]
pub fn plot_item_id(uuid: &str) -> String {
    format!("plotDiv{uuid}")
}

fn initial_width() -> f64 {
    web_sys::window()
        .and_then(|w| w.inner_width().ok())
        .and_then(|v| v.as_f64())
        .map_or(600.0, |w| w * 0.58)
}

#[component]
pub fn PlotContainer(
    config: SweepConfig,
    color_map: HashMap<String, String>,
    active: Option<Active>,
) -> Element {
    let axis = compute_x_axis(&config);
    let mut width = use_signal(initial_width);

    let color_for = |uuid: &str| {
        color_map
            .get(uuid)
            .cloned()
            .unwrap_or_else(|| "gray".into())
    };
    let is_active = |kind: ChannelKind, index: usize| {
        active.is_some_and(|a| a.kind == kind && a.index == index)
    };

    rsx! {
        div {
            class: "plot-list",
            onresize: move |evt| {
                if let Ok(size) = evt.data().get_content_box_size() {
                    if size.width > 0.0 {
                        width.set(size.width);
                    }
                }
            },
            for (i, channel) in config.bias_channels.iter().enumerate() {
                PlotCard {
                    key: "{channel.common_chan_attributes.uuid}",
                    uuid: channel.common_chan_attributes.uuid.clone(),
                    chan_name: channel.common_chan_attributes.chan_name.clone(),
                    device_id: channel.common_chan_attributes.device_id.clone(),
                    unit: format!(" {}", channel.common_chan_attributes.source_unit()),
                    color: color_for(&channel.common_chan_attributes.uuid),
                    is_active: is_active(ChannelKind::Bias, i),
                    trace: bias_trace(channel, &axis),
                    axis: axis.clone(),
                    width: width(),
                }
            }
            for (i, channel) in config.step_channels.iter().enumerate() {
                PlotCard {
                    key: "{channel.start_stop_channel.common_chan_attributes.uuid}",
                    uuid: channel.start_stop_channel.common_chan_attributes.uuid.clone(),
                    chan_name: channel.start_stop_channel.common_chan_attributes.chan_name.clone(),
                    device_id: channel.start_stop_channel.common_chan_attributes.device_id.clone(),
                    unit: format!(" {}", channel.start_stop_channel.common_chan_attributes.source_unit()),
                    color: color_for(&channel.start_stop_channel.common_chan_attributes.uuid),
                    is_active: is_active(ChannelKind::Step, i),
                    trace: step_trace(channel, &config, &axis),
                    axis: axis.clone(),
                    width: width(),
                }
            }
            for (i, channel) in config.sweep_channels.iter().enumerate() {
                PlotCard {
                    key: "{channel.start_stop_channel.common_chan_attributes.uuid}",
                    uuid: channel.start_stop_channel.common_chan_attributes.uuid.clone(),
                    chan_name: channel.start_stop_channel.common_chan_attributes.chan_name.clone(),
                    device_id: channel.start_stop_channel.common_chan_attributes.device_id.clone(),
                    unit: format!(" {}", channel.start_stop_channel.common_chan_attributes.source_unit()),
                    color: color_for(&channel.start_stop_channel.common_chan_attributes.uuid),
                    is_active: is_active(ChannelKind::Sweep, i),
                    trace: sweep_trace(channel, &config, &axis),
                    axis: axis.clone(),
                    width: width(),
                }
            }
        }
    }
}

#[component]
fn PlotCard(
    uuid: String,
    chan_name: String,
    device_id: String,
    unit: String,
    color: String,
    is_active: bool,
    trace: Trace,
    axis: XAxis,
    width: f64,
) -> Element {
    let border = if is_active {
        format!("1px solid {color}")
    } else {
        "1px solid var(--vscode-editorWidget-border)".to_string()
    };
    // The Angular plots use `--vscode-activityErrorBadge-foreground` here, but
    // several bundled themes (e.g. 2026 Dark) define it as pure white, which
    // washes out the selected plot. Use a selection colour that every theme
    // keeps readable against the editor background instead.
    let background = if is_active {
        "var(--vscode-editor-inactiveSelectionBackground)"
    } else {
        "var(--vscode-editor-background)"
    };
    let info_bg = if is_active {
        color.clone()
    } else {
        "var(--vscode-activityBar-border)".to_string()
    };
    let info_fg = if is_active {
        "black"
    } else {
        "var(--vscode-badge-foreground)"
    };
    let graph_label = format!("plotDiv{chan_name}");
    let item_id = plot_item_id(&uuid);

    rsx! {
        div {
            id: "{item_id}",
            class: "plot-item",
            style: "border: {border}; background-color: {background};",
            div {
                class: "plot-info",
                aria_label: "{chan_name}",
                style: "background-color: {info_bg}; color: {info_fg};",
                p { "{chan_name}" }
                span { class: "vertical-line" }
                p { "{device_id}" }
            }
            div { class: "plot-graph", aria_label: "{graph_label}",
                StepPlot {
                    trace,
                    x_max: axis.x_max(),
                    tick_difference: axis.tick_difference,
                    unit,
                    color,
                    width,
                    plot_id: uuid,
                }
            }
        }
    }
}
