use crate::model::{DnsRecordType, Ipv6DnsDecision, Ipv6DnsMode, Ipv6DnsPolicy};
use std::str::FromStr;
use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum Ipv6DnsPolicyError {
    #[error("invalid ipv6 dns mode: {0}")]
    InvalidMode(String),
}

impl Ipv6DnsPolicy {
    pub fn new(mode: Ipv6DnsMode) -> Self {
        Self { mode }
    }

    pub fn parse_mode(s: &str) -> Result<Ipv6DnsMode, Ipv6DnsPolicyError> {
        Ipv6DnsMode::from_str(s)
    }
}

impl FromStr for Ipv6DnsMode {
    type Err = Ipv6DnsPolicyError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "allow" => Ok(Ipv6DnsMode::Allow),
            "block" => Ok(Ipv6DnsMode::Block),
            other => Err(Ipv6DnsPolicyError::InvalidMode(other.to_string())),
        }
    }
}

pub fn evaluate(policy: &Ipv6DnsPolicy, record_type: DnsRecordType) -> Ipv6DnsDecision {
    match record_type {
        DnsRecordType::AAAA => match policy.mode {
            Ipv6DnsMode::Block => Ipv6DnsDecision {
                record_type,
                mode: policy.mode,
                allowed: false,
                reason: "aaaa_blocked".to_string(),
            },
            Ipv6DnsMode::Allow => Ipv6DnsDecision {
                record_type,
                mode: policy.mode,
                allowed: true,
                reason: "aaaa_allowed".to_string(),
            },
        },
        _ => Ipv6DnsDecision {
            record_type,
            mode: policy.mode,
            allowed: true,
            reason: "not_aaaa".to_string(),
        },
    }
}
