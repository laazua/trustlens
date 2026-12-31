use crate::model::{AnonymizationPolicy, AnonymizedLogRecord, LogField};
use ring::hmac;
use std::collections::HashSet;
use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum AnonymizationError {
    #[error("invalid anonymization policy")]
    InvalidPolicy,
}

impl AnonymizationPolicy {
    pub fn validate(&self) -> Result<(), AnonymizationError> {
        if self.scope_key.is_empty() {
            return Err(AnonymizationError::InvalidPolicy);
        }
        let mut seen = HashSet::new();
        for f in &self.fields {
            if f.trim().is_empty() {
                return Err(AnonymizationError::InvalidPolicy);
            }
            if !seen.insert(f.clone()) {
                return Err(AnonymizationError::InvalidPolicy);
            }
        }
        Ok(())
    }
}

fn anonymize_value(scope_key: &[u8], value: &str) -> String {
    let key = hmac::Key::new(hmac::HMAC_SHA256, scope_key);
    let tag = hmac::sign(&key, value.as_bytes());
    tag.as_ref().iter().map(|b| format!("{:02x}", b)).collect()
}

pub fn anonymize(
    policy: &AnonymizationPolicy,
    fields: &[LogField],
) -> Result<AnonymizedLogRecord, AnonymizationError> {
    policy.validate()?;
    let mut out = Vec::with_capacity(fields.len());
    for f in fields {
        let value = if policy.fields.iter().any(|k| k == &f.key) {
            anonymize_value(&policy.scope_key, &f.value)
        } else {
            f.value.clone()
        };
        out.push((f.key.clone(), value));
    }
    Ok(AnonymizedLogRecord { fields: out })
}
