use dioxus::prelude::*;

use super::automation_id;
use super::dom::{input_from_focus, input_from_keyboard, select_focused_input_soon};
use crate::util::si::{format_si, parse_to_decimal};

/// Text input showing an SI-formatted value (e.g. `1.5 mV`). Accepts SI
/// prefixes and optional units on entry; commits on blur or Enter and reverts
/// to the previous value when the entry does not parse.
#[component]
pub fn InputPlain(
    #[props(default)] label: String,
    automation_id: String,
    value: f64,
    #[props(default)] unit: String,
    #[props(default)] disabled: bool,
    on_change: EventHandler<f64>,
) -> Element {
    let aria = self::automation_id(&automation_id, disabled);
    let display = format_si(value, &unit);

    let commit = {
        let unit = unit.clone();
        let display = display.clone();
        move |input: web_sys::HtmlInputElement| {
            let raw = input.value();
            if raw == display {
                return;
            }
            match parse_to_decimal(&raw, Some(&unit)) {
                Some(parsed) => {
                    input.set_value(&format_si(parsed, &unit));
                    on_change.call(parsed);
                }
                None => input.set_value(&display),
            }
        }
    };

    rsx! {
        div { class: "input-plain",
            if !label.is_empty() {
                label { "{label}" }
            }
            input {
                aria_label: "{aria}",
                r#type: "text",
                disabled,
                value: "{display}",
                onblur: {
                    let commit = commit.clone();
                    move |evt| {
                        if let Some(input) = input_from_focus(&evt) {
                            commit(input);
                        }
                    }
                },
                onkeydown: move |evt| {
                    let key = evt.key();
                    if key == Key::Enter || key == Key::Tab {
                        if let Some(input) = input_from_keyboard(&evt) {
                            commit(input);
                        }
                    }
                    if key == Key::Tab {
                        select_focused_input_soon();
                    }
                },
            }
        }
    }
}
