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
}

impl CommonChanAttributes {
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
