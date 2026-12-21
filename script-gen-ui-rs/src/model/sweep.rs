use serde::{Deserialize, Serialize};

use super::channel::{BiasChannel, CommonChanAttributes, StepChannel, SweepChannel};
use super::device::Device;
use super::parameters::{ParameterFloat, ParameterInt, ParameterString};
use super::status::StatusMsg;

pub const MAX_POINT_COUNT: i32 = 60_000;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SmuTiming {
    pub nplc: ParameterFloat,
    pub aperture: ParameterFloat,
    pub source_auto_delay: ParameterString,
    pub source_delay: ParameterFloat,
    pub measure_auto_delay: ParameterString,
    pub measure_delay: ParameterFloat,
    pub nplc_type: ParameterString,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PsuTiming {
    pub rate: ParameterString,
    pub rate_normal: f64,
    pub rate_fast: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SweepTimingConfig {
    pub measure_count: ParameterInt,
    pub smu_timing: SmuTiming,
    pub psu_timing: PsuTiming,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GlobalParameters {
    pub sweep_timing_config: SweepTimingConfig,
    pub line_frequency: f64,
    pub overhead_time: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StepGlobalParameters {
    pub step_points: ParameterInt,
    pub step_to_sweep_delay: ParameterFloat,
    pub list_step: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SweepGlobalParameters {
    pub sweep_points: ParameterInt,
    pub list_sweep: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SweepConfig {
    pub global_parameters: GlobalParameters,
    #[serde(default)]
    pub bias_channels: Vec<BiasChannel>,
    #[serde(default)]
    pub step_channels: Vec<StepChannel>,
    #[serde(default)]
    pub sweep_channels: Vec<SweepChannel>,
    pub step_global_parameters: StepGlobalParameters,
    pub sweep_global_parameters: SweepGlobalParameters,
    #[serde(default)]
    pub device_list: Vec<Device>,
    #[serde(default, skip_serializing)]
    pub status_msg: Option<StatusMsg>,
    #[serde(default, skip_serializing)]
    pub active_statuses: Vec<StatusMsg>,
}

impl SweepConfig {
    /// A device can be assigned to a new channel if it is free and matches the
    /// connected system.
    #[must_use]
    pub fn has_available_device(&self) -> bool {
        self.device_list.iter().any(|d| !d.in_use && d.is_valid)
    }

    /// Finds the valid device a channel is assigned to, matching on both the
    /// address and the module model. Returns a user-facing reason otherwise.
    pub fn resolve_channel_device(&self, attrs: &CommonChanAttributes) -> Result<&Device, String> {
        resolve_channel_device(attrs, &self.device_list)
    }

    /// True when there is at least one sweep channel and every sweep channel
    /// is assigned to a valid device. Gates the sweep-wide controls.
    #[must_use]
    pub fn has_valid_sweep_device(&self) -> bool {
        !self.sweep_channels.is_empty()
            && self.sweep_channels.iter().all(|s| {
                self.resolve_channel_device(&s.start_stop_channel.common_chan_attributes)
                    .is_ok()
            })
    }
}

/// Equivalent of `resolveChannelDevice` in the Angular UI.
pub fn resolve_channel_device<'a>(
    attrs: &CommonChanAttributes,
    devices: &'a [Device],
) -> Result<&'a Device, String> {
    if attrs.device_model.is_empty() {
        return Err(format!(
            "Device {}: model is missing. Select a model explicitly.",
            attrs.device_id
        ));
    }
    let mut candidates = devices
        .iter()
        .filter(|d| d.id() == attrs.device_id && d.model == attrs.device_model);
    match (candidates.next(), candidates.next()) {
        (Some(_), Some(_)) => Err(format!(
            "Ambiguous device {} ({}). Select a unique device.",
            attrs.device_id, attrs.device_model
        )),
        (Some(device), None) if device.is_valid => Ok(device),
        _ => Err(format!(
            "Device {} ({}) is unavailable. Select a replacement.",
            attrs.device_id, attrs.device_model
        )),
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SweepModel {
    pub sweep_config: SweepConfig,
}

/// Shape of `IpcData::json_value` for configuration responses.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ServerData {
    pub sweep_model: SweepModel,
}

#[cfg(test)]
mod tests {
    use super::ServerData;
    use crate::model::IpcData;

    /// Responses captured from `script-gen-manager` (`SweepModel` after
    /// `auto_configure`, and again after `evaluate`) for three system layouts.
    const RESPONSES: [(&str, &str); 6] = [
        (
            "initial/localnode",
            include_str!("../../tests/fixtures/initial_response_localnode_three_modules.json"),
        ),
        (
            "initial/remote_node",
            include_str!("../../tests/fixtures/initial_response_remote_node_empty_slot.json"),
        ),
        (
            "initial/single_smu",
            include_str!("../../tests/fixtures/initial_response_single_smu.json"),
        ),
        (
            "evaluated/localnode",
            include_str!("../../tests/fixtures/evaluated_response_localnode_three_modules.json"),
        ),
        (
            "evaluated/remote_node",
            include_str!("../../tests/fixtures/evaluated_response_remote_node_empty_slot.json"),
        ),
        (
            "evaluated/single_smu",
            include_str!("../../tests/fixtures/evaluated_response_single_smu.json"),
        ),
    ];

    #[test]
    fn parses_backend_responses() {
        for (name, raw) in RESPONSES {
            let ipc: IpcData = serde_json::from_str(raw).unwrap_or_else(|e| panic!("{name}: {e}"));
            let data: ServerData =
                serde_json::from_str(&ipc.json_value).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert!(
                !data.sweep_model.sweep_config.device_list.is_empty(),
                "{name}: no devices"
            );
        }
    }

    #[test]
    fn parses_active_statuses_without_serializing_them_back() {
        let ipc: IpcData = serde_json::from_str(RESPONSES[3].1).unwrap();
        let mut payload: serde_json::Value = serde_json::from_str(&ipc.json_value).unwrap();
        payload["sweep_model"]["sweep_config"]["active_statuses"] =
            serde_json::json!([{"status_type": "Error", "message": "invalid channel"}]);

        let data: ServerData = serde_json::from_value(payload).unwrap();
        let config = data.sweep_model.sweep_config;
        assert_eq!(config.active_statuses.len(), 1);
        assert_eq!(config.active_statuses[0].message, "invalid channel");

        let outbound = serde_json::to_value(config).unwrap();
        assert!(outbound.get("active_statuses").is_none());
    }
}
