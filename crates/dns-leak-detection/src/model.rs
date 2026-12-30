use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DnsLeakStatus {
    Pass,
    LeakDetected,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DnsLeakCheck {
    pub name: String,
    pub status: DnsLeakStatus,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DnsLeakReport {
    pub status: DnsLeakStatus,
    pub checks: Vec<DnsLeakCheck>,
    pub recommendations: Vec<String>,
    pub checked_at_unix_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DnsLeakEvidence {
    pub dns_protection_enabled: bool,
    pub protected_query_handled_by_gateway: Option<bool>,
    pub bypass_signal_observed: Option<bool>,
}
