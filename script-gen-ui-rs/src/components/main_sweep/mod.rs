//! Main sweep view: input column (timing, bias/step/sweep sections) plus the
//! plot column. Equivalent to `main-sweep.component`.

pub mod section;
pub mod sections;
pub mod state;

pub use state::{Active, ChannelKind, MainState};

use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;

use crate::components::controls::dom::scroll_into_view;
use crate::components::plot::{plot_item_id, PlotContainer};
use crate::components::timing::Timing;
use crate::model::SweepConfig;
use crate::services::websocket::{use_app_data, use_backend, Backend};
use sections::{BiasSection, StepSection, SweepSection};

#[component]
pub fn MainSweep(config: SweepConfig, is_script_open: bool) -> Element {
    let data = use_app_data();
    let backend = use_backend();
    let mut state = use_context_provider(|| MainState::new(data, backend));

    // Runs whenever new configuration arrives from the backend.
    use_effect(move || {
        let revision = *data.revision.read();
        let Some(config) = data.sweep_config.peek().clone() else {
            return;
        };
        state.assign_colors(&config);
        if config.sweep_channels.is_empty() {
            state.set_section_expanded(ChannelKind::Sweep, false);
        }
        if revision > 0 {
            if let Some(uuid) = state.active_uuid(&config) {
                spawn(async move {
                    TimeoutFuture::new(110).await;
                    scroll_into_view(&plot_item_id(&uuid));
                });
            }
        }
    });

    let has_available = config.has_available_device();
    let show_timing = *state.show_timing.read();
    let timing = config.global_parameters.sweep_timing_config.clone();

    rsx! {
        div { class: "parent-container",
            div {
                class: "input-container",
                style: "overflow: auto; max-height: 100vh; min-width: min-content; min-height: 40vh;",
                div { class: "timing-autorangebox",
                    div { aria_label: "timingTab",
                        button {
                            class: "timing",
                            class: if show_timing { "timing-open" },
                            aria_label: "timing",
                            onclick: move |_| state.show_timing.set(true),
                            "Timing"
                        }
                        if show_timing {
                            Timing {
                                timing,
                                on_change: move |t| state.evaluate(|c| {
                                    c.global_parameters.sweep_timing_config = t;
                                }),
                                on_close: move |()| state.show_timing.set(false),
                            }
                        }
                    }
                    div { class: "script-actions",
                        button {
                            aria_label: "SaveAsScript",
                            class: "open-script",
                            title: "Choose a location and generate the script",
                            onclick: move |_| Backend::request_save_as_location(),
                            "Save As"
                        }
                        button {
                            aria_label: "OpenScript",
                            class: "open-script",
                            class: if is_script_open { "script-open" },
                            aria_pressed: is_script_open,
                            title: "Regenerate and open the current session’s script",
                            onclick: move |_| backend.open_script(),
                            "Open Script"
                        }
                    }
                }

                BiasSection { config: config.clone(), has_available }
                StepSection { config: config.clone(), has_available }
                SweepSection { config: config.clone(), has_available }
            }

            div { class: "plot-container", style: "overflow: auto; max-height: 100vh",
                PlotContainer {
                    config: config.clone(),
                    color_map: state.color_map.read().clone(),
                    active: *state.active.read(),
                }
            }
        }
    }
}
