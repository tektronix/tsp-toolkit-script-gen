use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StatusType {
    Info,
    Warning,
    Error,
}

impl StatusType {
    #[must_use]
    pub fn css_class(self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::Warning => "warning",
            Self::Error => "error",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatusMsg {
    pub status_type: StatusType,
    pub message: String,
    #[serde(default)]
    pub time_stamp: String,
    /// How long the banner shows the message. `None` uses the default;
    /// `Some(0)` keeps it until the next status update.
    #[serde(default)]
    pub timeout_ms: Option<u64>,
}

impl StatusMsg {
    #[must_use]
    pub fn new(status_type: StatusType, message: impl Into<String>) -> Self {
        Self {
            status_type,
            message: message.into(),
            time_stamp: String::new(),
            timeout_ms: None,
        }
    }
}
