use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DnsLogMode {
    Off,
    Minimal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DnsLogEvent {
    pub event_kind: String,
    pub outcome: String,
    pub domain: Option<String>,
    #[serde(default)]
    pub addresses: Vec<String>,
    pub reason_code: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DnsLogRecord {
    pub event_kind: String,
    pub outcome: String,
    pub reason_code: Option<String>,
}
