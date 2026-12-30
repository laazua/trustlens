use std::collections::BTreeMap;
use std::net::IpAddr;

use crate::error::NodeRegistryError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NodeStatus {
    Enabled,
    Disabled,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeRecord {
    pub id: String,
    pub endpoint: String,
    pub egress_ip: String,
    pub status: NodeStatus,
    pub country_code: Option<String>,
    pub region: Option<String>,
}

#[derive(Debug, Default, Clone)]
pub struct EgressNodeRegistry {
    nodes: BTreeMap<String, NodeRecord>,
}

impl EgressNodeRegistry {
    pub fn new() -> Self {
        Self {
            nodes: BTreeMap::new(),
        }
    }

    pub fn register(&mut self, record: NodeRecord) -> Result<(), NodeRegistryError> {
        validate_record(&record)?;
        if self.nodes.contains_key(&record.id) {
            return Err(NodeRegistryError::DuplicateId { id: record.id });
        }
        self.nodes.insert(record.id.clone(), record);
        Ok(())
    }

    pub fn get(&self, id: &str) -> Result<&NodeRecord, NodeRegistryError> {
        self.nodes
            .get(id)
            .ok_or_else(|| NodeRegistryError::NotFound { id: id.to_string() })
    }

    pub fn list(&self) -> Vec<NodeRecord> {
        self.nodes.values().cloned().collect()
    }

    pub fn set_status(&mut self, id: &str, status: NodeStatus) -> Result<(), NodeRegistryError> {
        let node = self
            .nodes
            .get_mut(id)
            .ok_or_else(|| NodeRegistryError::NotFound { id: id.to_string() })?;
        node.status = status;
        Ok(())
    }
}

fn validate_record(record: &NodeRecord) -> Result<(), NodeRegistryError> {
    if record.id.trim().is_empty() {
        return Err(invalid("id", "must not be empty"));
    }
    if record.endpoint.trim().is_empty() {
        return Err(invalid("endpoint", "must not be empty"));
    }
    if record.egress_ip.trim().is_empty() {
        return Err(invalid("egress_ip", "must not be empty"));
    }
    record
        .egress_ip
        .parse::<IpAddr>()
        .map_err(|e| invalid("egress_ip", &format!("invalid IP address: {e}")))?;
    if let Some(cc) = &record.country_code {
        let t = cc.trim();
        if t.len() != 2 || !t.chars().all(|c| c.is_ascii_alphabetic()) {
            return Err(invalid("country_code", "must be a 2-letter country code"));
        }
    }
    if let Some(r) = &record.region {
        if r.trim().is_empty() {
            return Err(invalid("region", "must not be empty when provided"));
        }
    }
    Ok(())
}

fn invalid(field: &str, reason: &str) -> NodeRegistryError {
    NodeRegistryError::InvalidField {
        field: field.to_string(),
        reason: reason.to_string(),
    }
}
