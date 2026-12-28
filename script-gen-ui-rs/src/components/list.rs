use std::rc::Rc;

use dioxus::prelude::*;

use crate::components::controls::{Icon, IconKind, InputNumeric, InputPlain};
use crate::components::draggable::{Draggable, Position};
use crate::model::ParameterFloat;

/// One column of the list editor: a channel and its list of values.
#[derive(Debug, Clone, PartialEq)]
pub struct NamedList {
    pub chan_name: String,
    pub list: Vec<ParameterFloat>,
    pub is_device_valid: bool,
}

/// Popup for editing list sweeps / list steps point by point.
#[component]
pub fn ListPopup(
    lists: Vec<NamedList>,
    points_or_steps: i32,
    #[props(default = true)] points_editable: bool,
    initial_position: Option<Position>,
    #[props(default)] on_position_change: Option<EventHandler<Position>>,
    on_close: EventHandler<()>,
    on_lists_change: EventHandler<Vec<NamedList>>,
    on_points_change: EventHandler<i32>,
) -> Element {
    let lists = Rc::new(lists);
    let rows = lists.first().map_or(0, |l| l.list.len());

    rsx! {
        Draggable {
            class: "sweep-list-popup",
            aria_label: "listPopup",
            initial_position,
            on_position_change,
            header: rsx! {
                div { class: "sweep-list-popup-header",
                    h3 { style: "margin: 0", "List" }
                    button {
                        r#type: "button",
                        class: "button",
                        aria_label: "closeListTab",
                        onclick: move |_| on_close.call(()),
                        Icon { kind: IconKind::Close },
                    }
                }
            },
            div { class: "sweep-list-popup-content",
                div { class: "outer-container",
                    div { style: "width: 14vw",
                        InputNumeric {
                            label: "Points/Steps",
                            automation_id: "numberOfPointsOrSteps",
                            value: f64::from(points_or_steps),
                            disabled: !points_editable,
                            on_change: move |v: f64| on_points_change.call(v as i32),
                        }
                    }
                    div { class: "sweep-list-popup-inputs",
                        table {
                            thead {
                                tr {
                                    th {
                                        class: "sticky-col sticky-header point-col",
                                        style: "position: sticky !important; z-index: 6",
                                        "Point #"
                                    }
                                    for l in lists.iter() {
                                        th { key: "{l.chan_name}", class: "sticky-header", "{l.chan_name}" }
                                    }
                                }
                            }
                            tbody {
                                for i in 0..rows {
                                    tr { key: "{i}",
                                        td { class: "sticky-col point-col", "{i + 1}" }
                                        for (col, l) in lists.iter().enumerate() {
                                            td { key: "{l.chan_name}",
                                                if let Some(point) = l.list.get(i) {
                                                    InputPlain {
                                                        unit: point.unit.clone().unwrap_or_default(),
                                                        automation_id: "point-{i + 1}-{l.chan_name}",
                                                        value: point.value,
                                                        disabled: !l.is_device_valid,
                                                        on_change: {
                                                            let lists = Rc::clone(&lists);
                                                            move |v: f64| {
                                                                let mut updated = (*lists).clone();
                                                                if let Some(p) = updated[col].list.get_mut(i) {
                                                                    p.value = v;
                                                                }
                                                                on_lists_change.call(updated);
                                                            }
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
                }
            }
        }
    }
}
