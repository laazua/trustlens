use crate::model::{SessionMode, SessionState};
use std::collections::BTreeMap;
use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum SessionError {
    #[error("invalid session")]
    Invalid,
    #[error("session closed")]
    Closed,
    #[error("persistence not allowed")]
    PersistenceDenied,
}

impl SessionState {
    pub fn new(id: impl Into<String>, mode: SessionMode) -> Result<Self, SessionError> {
        let id = id.into();
        if id.trim().is_empty() {
            return Err(SessionError::Invalid);
        }
        Ok(Self {
            id,
            mode,
            closed: false,
            data: BTreeMap::new(),
        })
    }

    pub fn put(&mut self, key: String, value: String) -> Result<(), SessionError> {
        if self.closed {
            return Err(SessionError::Closed);
        }
        self.data.insert(key, value);
        Ok(())
    }

    pub fn get(&self, key: &str) -> Result<Option<&str>, SessionError> {
        if self.closed {
            return Err(SessionError::Closed);
        }
        Ok(self.data.get(key).map(String::as_str))
    }

    pub fn close(&mut self) {
        self.data.clear();
        self.closed = true;
    }

    pub fn persist(&self) -> Result<(), SessionError> {
        Err(SessionError::PersistenceDenied)
    }
}
