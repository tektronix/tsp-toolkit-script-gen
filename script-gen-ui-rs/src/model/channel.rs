use serde::{Deserialize, Serialize};

use super::parameters::{ParameterFloat, ParameterString};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChannelRange {
    #[serde(default)]
    pub range: Vec<String>,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommonChanAttributes {
    pub uuid: String,
    pub chan_name: String,
    pub source_function: ParameterString,
    pub meas_function: ParameterString,
    pub source_range: ChannelRange,
    pub meas_range: ChannelRange,
    #[serde(default)]
    pub source_limiti: Option<ParameterFloat>,
    #[serde(default)]
    pub source_limitv: Option<ParameterFloat>,
    #[serde(default)]
    pub sense_mode: Option<ParameterString>,
    pub device_id: String,
    /// Module model of the assigned device. Empty for sessions saved before
    /// TSP-Link support; the backend backfills it on load.
    #[serde(default)]
    pub device_model: String,
}

impl CommonChanAttributes {
    /// The (address, model) pair that identifies the channel's device. With
    /// TSP-Link, the same address can exist on several nodes with different
    /// modules, so the address alone is not unique.
    #[must_use]
    pub fn device_identity(&self) -> DeviceIdentity {
        DeviceIdentity {
            device_id: self.device_id.clone(),
            device_model: self.device_model.clone(),
        }
    }

    #[must_use]
    pub fn matches_device(&self, identity: &DeviceIdentity) -> bool {
        self.device_id == identity.device_id && self.device_model == identity.device_model
    }

    #[must_use]
    pub fn is_voltage_source(&self) -> bool {
        self.source_function.value == "Voltage"
    }

    #[must_use]
    pub fn is_current_source(&self) -> bool {
        self.source_function.value == "Current"
    }

    /// Unit suffix used by plots: "V" for voltage sources, "A" otherwise.
    #[must_use]
    pub fn source_unit(&self) -> &'static str {
        if self.is_voltage_source() {
            "V"
        } else {
            "A"
        }
    }
}

/// Identifies a device by address and module model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceIdentity {
    pub device_id: String,
    pub device_model: String,
}

/// A channel being moved from one device to another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceIdentityChange {
    pub old: DeviceIdentity,
    pub new: DeviceIdentity,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BiasChannel {
    pub common_chan_attributes: CommonChanAttributes,
    pub bias: ParameterFloat,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StartStopChannel {
    pub common_chan_attributes: CommonChanAttributes,
    pub start: ParameterFloat,
    pub stop: ParameterFloat,
    pub style: ParameterString,
    #[serde(default)]
    pub list: Vec<ParameterFloat>,
    #[serde(default)]
    pub asymptote: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StepChannel {
    pub start_stop_channel: StartStopChannel,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SweepChannel {
    pub start_stop_channel: StartStopChannel,
}
