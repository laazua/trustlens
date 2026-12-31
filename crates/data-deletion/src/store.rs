use crate::model::{DataRecord, DeletionReport, DeletionRequest};
use std::collections::BTreeMap;
use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum DeletionError {
    #[error("invalid deletion request")]
    InvalidRequest,
    #[error("invalid record")]
    InvalidRecord,
}

#[derive(Debug, Default, Clone)]
pub struct DataStore {
    records: BTreeMap<String, DataRecord>,
}

impl DataStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn put(&mut self, record: DataRecord) -> Result<(), DeletionError> {
        if record.id.trim().is_empty() || record.scope.trim().is_empty() {
            return Err(DeletionError::InvalidRecord);
        }
        self.records.insert(record.id.clone(), record);
        Ok(())
    }

    pub fn get(&self, id: &str) -> Option<&DataRecord> {
        self.records.get(id)
    }

    pub fn delete(&mut self, request: DeletionRequest) -> Result<DeletionReport, DeletionError> {
        match &request {
            DeletionRequest::ById { id } if id.trim().is_empty() => {
                return Err(DeletionError::InvalidRequest);
            }
            DeletionRequest::ByScope { scope } if scope.trim().is_empty() => {
                return Err(DeletionError::InvalidRequest);
            }
            _ => {}
        }
        let deleted_count = match request {
            DeletionRequest::ById { id } => usize::from(self.records.remove(&id).is_some()),
            DeletionRequest::ByScope { scope } => {
                let before = self.records.len();
                self.records.retain(|_, r| r.scope != scope);
                before - self.records.len()
            }
        };
        Ok(DeletionReport { deleted_count })
    }
}
