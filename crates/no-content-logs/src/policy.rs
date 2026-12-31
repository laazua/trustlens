use crate::model::{ContentLogPolicy, LogField, SanitizedLogRecord};
use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum NoContentLogError {
    #[error("content logging is not allowed")]
    ContentNotAllowed,
}

impl ContentLogPolicy {
    pub fn validate(&self) -> Result<(), NoContentLogError> {
        if self.allow_content {
            return Err(NoContentLogError::ContentNotAllowed);
        }
        Ok(())
    }
}

impl Default for ContentLogPolicy {
    fn default() -> Self {
        Self {
            allow_content: false,
            allowed_metadata_keys: Vec::new(),
        }
    }
}

pub fn sanitize(
    policy: &ContentLogPolicy,
    fields: &[LogField],
) -> Result<SanitizedLogRecord, NoContentLogError> {
    policy.validate()?;
    let mut out = Vec::new();
    for f in fields {
        if f.is_content {
            continue;
        }
        if policy.allowed_metadata_keys.iter().any(|k| k == &f.key) {
            out.push((f.key.clone(), f.value.clone()));
        }
        // unknown keys dropped (sensitive by default)
    }
    Ok(SanitizedLogRecord { fields: out })
}
