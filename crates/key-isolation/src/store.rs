use crate::model::{BusinessRecord, IsolationPolicy, KeyRecord};
use std::collections::BTreeMap;
use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum IsolationError {
    #[error("invalid isolation config")]
    InvalidConfig,
    #[error("invalid record")]
    InvalidRecord,
}

fn norm(id: &str) -> String {
    id.trim().to_lowercase()
}

impl IsolationPolicy {
    pub fn validate(&self) -> Result<(), IsolationError> {
        let k = norm(&self.key_store_id);
        let b = norm(&self.business_store_id);
        if k.is_empty() || b.is_empty() || k == b {
            return Err(IsolationError::InvalidConfig);
        }
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct IsolatedStores {
    policy: IsolationPolicy,
    key_store: BTreeMap<String, Vec<u8>>,
    business_store: BTreeMap<String, String>,
}

impl IsolatedStores {
    pub fn new(policy: IsolationPolicy) -> Result<Self, IsolationError> {
        policy.validate()?;
        Ok(Self {
            policy,
            key_store: BTreeMap::new(),
            business_store: BTreeMap::new(),
        })
    }

    pub fn put_key(&mut self, record: KeyRecord) -> Result<(), IsolationError> {
        if record.id.trim().is_empty() || record.material.is_empty() {
            return Err(IsolationError::InvalidRecord);
        }
        self.key_store.insert(record.id, record.material);
        Ok(())
    }

    pub fn get_key(&self, id: &str) -> Option<&[u8]> {
        self.key_store.get(id).map(Vec::as_slice)
    }

    pub fn put_business(&mut self, record: BusinessRecord) -> Result<(), IsolationError> {
        if record.id.trim().is_empty() {
            return Err(IsolationError::InvalidRecord);
        }
        self.business_store.insert(record.id, record.payload);
        Ok(())
    }

    pub fn get_business(&self, id: &str) -> Option<&str> {
        self.business_store.get(id).map(String::as_str)
    }

    pub fn policy(&self) -> &IsolationPolicy {
        &self.policy
    }
}
