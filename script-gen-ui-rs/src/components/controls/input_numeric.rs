use dioxus::prelude::*;

use super::automation_id;
use super::dom::{input_from_focus, input_from_keyboard, select_focused_input_soon};
use crate::util::si::format_number;

/// Numeric input that commits on blur or Enter. Non-integer values are floored
/// unless `float_allowed` is set; invalid input reverts to the previous value.
#[component]
pub fn InputNumeric(
    label: String,
    automation_id: String,
    value: f64,
    #[props(default)] disabled: bool,
    #[props(default)] float_allowed: bool,
    on_change: EventHandler<f64>,
) -> Element {
    let aria = self::automation_id(&automation_id, disabled);
    let display = format_number(value);

    let commit = move |input: web_sys::HtmlInputElement| {
        let raw = input.value();
        if raw == display_for(value) {
            return;
        }
        match raw.trim().parse::<f64>() {
            Ok(parsed) if parsed.is_finite() => {
                let new_value = if float_allowed {
                    parsed
                } else {
                    parsed.floor()
                };
                input.set_value(&format_number(new_value));
                // Exact comparison is intended: only skip when nothing changed at all.
                if new_value.to_bits() != value.to_bits() {
                    on_change.call(new_value);
                }
            }
            _ => input.set_value(&display_for(value)),
        }
    };

    rsx! {
        div { class: "input-numeric",
            label { "{label}" }
            input {
                aria_label: "{aria}",
                r#type: "number",
                disabled,
                value: "{display}",
                onblur: move |evt| {
                    if let Some(input) = input_from_focus(&evt) {
                        commit(input);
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

fn display_for(value: f64) -> String {
    format_number(value)
}
