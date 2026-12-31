use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogRetentionPolicy {
    pub retention_secs: u64,
}

impl Default for LogRetentionPolicy {
    fn default() -> Self {
        Self {
            retention_secs: 7 * 24 * 60 * 60,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogRecordMeta {
    pub id: String,
    pub created_at_unix: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct PurgeReport {
    pub removed: usize,
    pub remaining: usize,
}
