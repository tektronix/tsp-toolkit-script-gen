use serde::{Deserialize, Serialize};

/// Envelope exchanged with the backend over the websocket. `json_value` is a
/// JSON document encoded as a string (double-encoded), matching the backend.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IpcData {
    pub request_type: String,
    #[serde(default)]
    pub additional_info: String,
    #[serde(default)]
    pub json_value: String,
}

impl IpcData {
    #[must_use]
    pub fn new(request_type: &str, additional_info: &str, json_value: String) -> Self {
        Self {
            request_type: request_type.to_string(),
            additional_info: additional_info.to_string(),
            json_value,
        }
    }

    /// Serialises `payload` into `json_value`.
    pub fn with_payload<T: Serialize>(
        request_type: &str,
        additional_info: &str,
        payload: &T,
    ) -> Result<Self, serde_json::Error> {
        Ok(Self::new(
            request_type,
            additional_info,
            serde_json::to_string(payload)?,
        ))
    }
}
