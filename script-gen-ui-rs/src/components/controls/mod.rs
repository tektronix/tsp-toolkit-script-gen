//! Reusable form controls, equivalent to `components/controls/*`.

pub mod channel_dropdown;
pub mod dom;
pub mod dropdown;
pub mod icons;
pub mod input_numeric;
pub mod input_plain;
pub mod input_toggle;
pub mod tooltip;

pub use channel_dropdown::{channel_device_options, ChannelDropdown, ChannelOption};
pub use dropdown::Dropdown;
pub use icons::{Icon, IconKind};
pub use input_numeric::InputNumeric;
pub use input_plain::InputPlain;
pub use input_toggle::InputToggle;
pub use tooltip::Tooltip;

/// Automation IDs get a `-Disabled` suffix when the control is disabled so
/// UI tests can tell the two states apart.
#[must_use]
pub fn automation_id(id: &str, disabled: bool) -> String {
    if disabled {
        format!("{id}-Disabled")
    } else {
        id.to_string()
    }
}
