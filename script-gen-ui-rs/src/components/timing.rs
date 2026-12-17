use dioxus::prelude::*;

use crate::components::controls::{
    Dropdown, Icon, IconKind, InputNumeric, InputPlain, InputToggle,
};
use crate::components::draggable::Draggable;
use crate::model::SweepTimingConfig;

/// Timing popup. Every edit emits the full updated `SweepTimingConfig`.
#[component]
pub fn Timing(
    timing: SweepTimingConfig,
    on_change: EventHandler<SweepTimingConfig>,
    on_close: EventHandler<()>,
) -> Element {
    let smu = &timing.smu_timing;
    let psu = &timing.psu_timing;
    let source_delay_disabled = smu.source_auto_delay.value != "OFF";
    let measure_delay_disabled = smu.measure_auto_delay.value != "OFF";

    // Each closure clones the current config, applies one edit and emits it.
    macro_rules! update {
        (|$cfg:ident, $v:ident $(: $t:ty)?| $body:expr) => {{
            let timing = timing.clone();
            move |$v $(: $t)?| {
                let mut $cfg = timing.clone();
                $body;
                on_change.call($cfg);
            }
        }};
    }

    rsx! {
        div { class: "popup",
            Draggable {
                class: "popup-content",
                aria_label: "TimingPopup",
                header: rsx! {
                    div { class: "popup-header",
                        h3 { id: "timingLabel", "Timing" }
                        button {
                            class: "button",
                            aria_label: "closeTiming",
                            onclick: move |_| on_close.call(()),
                            Icon { kind: IconKind::Close }
                        }
                    }
                },
                div { class: "measure-count",
                    InputNumeric {
                        automation_id: "MeasureCount",
                        label: "Measure Count (per step)",
                        value: f64::from(timing.measure_count.value),
                        on_change: update!(|c, v: f64| c.measure_count.value = v as i32),
                    }
                }
                h3 { id: "SMUTimingLabel", "SMU Timing" }
                div { id: "SMUTiming", class: "popup-container",
                    div {
                        InputToggle {
                            automation_id: "selectedType",
                            label: "Selected Type",
                            options: smu.nplc_type.range.clone(),
                            selected: smu.nplc_type.value.clone(),
                            on_change: update!(|c, v: String| c.smu_timing.nplc_type.value = v),
                        }
                    }
                    if smu.nplc_type.value == "NPLC" {
                        div {
                            InputNumeric {
                                automation_id: "NPLC Textbox",
                                label: "NPLC",
                                float_allowed: true,
                                value: smu.nplc.value,
                                on_change: update!(|c, v: f64| c.smu_timing.nplc.value = v),
                            }
                        }
                    }
                    if smu.nplc_type.value == "Aperture" {
                        div {
                            InputPlain {
                                automation_id: "Aperture Textbox",
                                label: "Aperture",
                                unit: smu.aperture.unit.clone().unwrap_or_default(),
                                value: smu.aperture.value,
                                on_change: update!(|c, v: f64| c.smu_timing.aperture.value = v),
                            }
                        }
                    }
                    div {
                        Dropdown {
                            automation_id: "SourceAutoDelay",
                            label: "Source Auto Delay",
                            selected: smu.source_auto_delay.value.clone(),
                            options: smu.source_auto_delay.range.clone(),
                            on_change: update!(|c, v: String| c.smu_timing.source_auto_delay.value = v),
                        }
                    }
                    div { class: if source_delay_disabled { "disabled" },
                        InputPlain {
                            automation_id: "SourceDelay",
                            label: "Source Delay",
                            disabled: source_delay_disabled,
                            unit: smu.source_delay.unit.clone().unwrap_or_default(),
                            value: smu.source_delay.value,
                            on_change: update!(|c, v: f64| c.smu_timing.source_delay.value = v),
                        }
                    }
                    div {
                        Dropdown {
                            automation_id: "MeasureAutoDelay",
                            label: "Measure Auto Delay",
                            selected: smu.measure_auto_delay.value.clone(),
                            options: smu.measure_auto_delay.range.clone(),
                            on_change: update!(|c, v: String| c.smu_timing.measure_auto_delay.value = v),
                        }
                    }
                    div { class: if measure_delay_disabled { "disabled" },
                        InputPlain {
                            automation_id: "MeasureDelay",
                            label: "Measure Delay",
                            disabled: measure_delay_disabled,
                            unit: smu.measure_delay.unit.clone().unwrap_or_default(),
                            value: smu.measure_delay.value,
                            on_change: update!(|c, v: f64| c.smu_timing.measure_delay.value = v),
                        }
                    }
                }
                h3 { id: "PSUTimingLabel", "PSU Timing" }
                div { id: "PSUTiming", class: "popup-container",
                    div {
                        Dropdown {
                            automation_id: "rateSelect",
                            label: "Rate",
                            selected: psu.rate.value.clone(),
                            options: psu.rate.range.clone(),
                            on_change: update!(|c, v: String| c.psu_timing.rate.value = v),
                        }
                    }
                }
            }
        }
    }
}
