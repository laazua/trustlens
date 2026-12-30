use crate::model::{DnsLogEvent, DnsLogMode, DnsLogRecord};
use serde::{Deserialize, Serialize};
use std::str::FromStr;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DnsLogPolicy {
    pub mode: DnsLogMode,
}

impl Default for DnsLogPolicy {
    fn default() -> Self {
        Self {
            mode: DnsLogMode::Minimal,
        }
    }
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum DnsLogPolicyError {
    #[error("invalid dns log mode: {0}")]
    InvalidMode(String),
}

impl DnsLogPolicy {
    pub fn new(mode: DnsLogMode) -> Self {
        Self { mode }
    }

    pub fn parse_mode(s: &str) -> Result<DnsLogMode, DnsLogPolicyError> {
        DnsLogMode::from_str(s)
    }

    pub fn sanitize(&self, event: &DnsLogEvent) -> Option<DnsLogRecord> {
        match self.mode {
            DnsLogMode::Off => None,
            DnsLogMode::Minimal => Some(DnsLogRecord {
                event_kind: event.event_kind.clone(),
                outcome: event.outcome.clone(),
                reason_code: event.reason_code.clone(),
            }),
        }
    }
}

impl FromStr for DnsLogMode {
    type Err = DnsLogPolicyError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "off" => Ok(DnsLogMode::Off),
            "minimal" => Ok(DnsLogMode::Minimal),
            other => Err(DnsLogPolicyError::InvalidMode(other.to_string())),
        }
    }
}
