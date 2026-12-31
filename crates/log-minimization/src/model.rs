use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MetadataField {
    pub key: String,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogMinimizationPolicy {
    pub allowed_keys: Vec<String>,
}

impl Default for LogMinimizationPolicy {
    fn default() -> Self {
        Self {
            allowed_keys: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct MinimizedLogRecord {
    pub fields: Vec<(String, String)>,
}
