use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ipv6DnsMode {
    Allow,
    Block,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DnsRecordType {
    A,
    AAAA,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ipv6DnsPolicy {
    pub mode: Ipv6DnsMode,
}

impl Default for Ipv6DnsPolicy {
    fn default() -> Self {
        Self {
            mode: Ipv6DnsMode::Block,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ipv6DnsDecision {
    pub record_type: DnsRecordType,
    pub mode: Ipv6DnsMode,
    pub allowed: bool,
    pub reason: String,
}
