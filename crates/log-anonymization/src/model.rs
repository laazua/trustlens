use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnonymizationPolicy {
    pub scope_key: Vec<u8>,
    pub fields: Vec<String>,
}

impl fmt::Debug for AnonymizationPolicy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AnonymizationPolicy")
            .field("scope_key", &"[REDACTED]")
            .field("fields", &self.fields)
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogField {
    pub key: String,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct AnonymizedLogRecord {
    pub fields: Vec<(String, String)>,
}
