use crate::model::{LogRecordMeta, LogRetentionPolicy, PurgeReport};
use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum LogLifecycleError {
    #[error("invalid retention policy")]
    InvalidRetention,
}

impl LogRetentionPolicy {
    pub fn validate(&self) -> Result<(), LogLifecycleError> {
        if self.retention_secs == 0 {
            return Err(LogLifecycleError::InvalidRetention);
        }
        Ok(())
    }
}

pub fn is_expired(
    policy: &LogRetentionPolicy,
    created_at_unix: u64,
    now_unix: u64,
) -> Result<bool, LogLifecycleError> {
    policy.validate()?;
    Ok(now_unix.saturating_sub(created_at_unix) >= policy.retention_secs)
}

pub fn purge_expired(
    policy: &LogRetentionPolicy,
    records: &mut Vec<LogRecordMeta>,
    now_unix: u64,
) -> Result<PurgeReport, LogLifecycleError> {
    policy.validate()?;
    let before = records.len();
    records.retain(|r| now_unix.saturating_sub(r.created_at_unix) < policy.retention_secs);
    let remaining = records.len();
    Ok(PurgeReport {
        removed: before - remaining,
        remaining,
    })
}
