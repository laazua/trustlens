use crate::model::{LogMinimizationPolicy, MetadataField, MinimizedLogRecord};
use std::collections::HashSet;
use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum LogMinimizationError {
    #[error("invalid allowed key")]
    InvalidKey,
    #[error("duplicate allowed key: {0}")]
    DuplicateKey(String),
}

impl LogMinimizationPolicy {
    pub fn validate(&self) -> Result<(), LogMinimizationError> {
        let mut seen = HashSet::new();
        for k in &self.allowed_keys {
            if k.trim().is_empty() {
                return Err(LogMinimizationError::InvalidKey);
            }
            if !seen.insert(k.clone()) {
                return Err(LogMinimizationError::DuplicateKey(k.clone()));
            }
        }
        Ok(())
    }
}

pub fn minimize(
    policy: &LogMinimizationPolicy,
    fields: &[MetadataField],
) -> Result<MinimizedLogRecord, LogMinimizationError> {
    policy.validate()?;
    let mut out = Vec::new();
    for f in fields {
        if policy.allowed_keys.iter().any(|k| k == &f.key) {
            out.push((f.key.clone(), f.value.clone()));
        }
    }
    Ok(MinimizedLogRecord { fields: out })
}
