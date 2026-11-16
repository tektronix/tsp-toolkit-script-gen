use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeviceType {
    Smu,
    Psu,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Device {
    pub node_id: String,
    pub slot_id: String,
    pub chan_num: i32,
    #[serde(rename = "_id")]
    pub id: String,
    pub model: String,
    #[serde(rename = "device_type")]
    pub kind: DeviceType,
    pub in_use: bool,
    pub is_valid: bool,
    #[serde(default)]
    pub fw_version: String,
}

impl Device {
    /// Mirrors the backend `Device::get_id` value that channels store in `device_id`.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }
}
