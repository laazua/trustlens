use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DnsPollutionStatus {
    Clean,
    Polluted,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DnsPollutionCheck {
    pub name: String,
    pub status: DnsPollutionStatus,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DnsPollutionReport {
    pub status: DnsPollutionStatus,
    pub checks: Vec<DnsPollutionCheck>,
    pub recommendations: Vec<String>,
    pub checked_at_unix_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DnsPollutionEvidence {
    pub observed_addresses: Vec<String>,
    pub trusted_baseline_addresses: Option<Vec<String>>,
    pub response_received: bool,
}
