use crate::model::{DnsPolicyAction, DnsPolicyRule};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::net::IpAddr;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DnsPolicyConfig {
    pub default_action: DnsPolicyAction,
    #[serde(default)]
    pub rules: Vec<DnsPolicyRule>,
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum DnsPolicyError {
    #[error("invalid domain: {0}")]
    InvalidDomain(String),
    #[error("conflicting rule for domain: {0}")]
    Conflict(String),
    #[error("invalid custom addresses for domain: {0}")]
    InvalidCustomAddresses(String),
    #[error("unexpected custom addresses for domain: {0}")]
    UnexpectedCustomAddresses(String),
}

impl DnsPolicyConfig {
    pub fn validate(&self) -> Result<(), DnsPolicyError> {
        let mut seen = HashSet::new();
        for rule in &self.rules {
            let domain = normalize_domain(&rule.domain)
                .ok_or_else(|| DnsPolicyError::InvalidDomain(rule.domain.clone()))?;
            if !seen.insert(domain.clone()) {
                return Err(DnsPolicyError::Conflict(domain));
            }
            match rule.action {
                DnsPolicyAction::Custom => {
                    if rule.custom_addresses.is_empty() {
                        return Err(DnsPolicyError::InvalidCustomAddresses(domain));
                    }
                    if rule
                        .custom_addresses
                        .iter()
                        .any(|a| a.parse::<IpAddr>().is_err())
                    {
                        return Err(DnsPolicyError::InvalidCustomAddresses(domain));
                    }
                }
                DnsPolicyAction::Allow | DnsPolicyAction::Block => {
                    if !rule.custom_addresses.is_empty() {
                        return Err(DnsPolicyError::UnexpectedCustomAddresses(domain));
                    }
                }
            }
        }
        Ok(())
    }

    pub fn normalized_rules(&self) -> Result<Vec<(String, DnsPolicyRule)>, DnsPolicyError> {
        self.validate()?;
        let mut out = Vec::new();
        for rule in &self.rules {
            let domain = normalize_domain(&rule.domain)
                .ok_or_else(|| DnsPolicyError::InvalidDomain(rule.domain.clone()))?;
            out.push((domain, rule.clone()));
        }
        Ok(out)
    }
}

pub fn normalize_domain(input: &str) -> Option<String> {
    let d = input.trim().trim_end_matches('.').to_ascii_lowercase();
    if d.is_empty() { None } else { Some(d) }
}

use crate::model::{DomainAccessAction, DomainAccessPolicy, DomainAccessRule};

impl DomainAccessPolicy {
    pub fn validate(&self) -> Result<(), DnsPolicyError> {
        let mut seen = std::collections::HashSet::new();
        for rule in &self.rules {
            let domain = normalize_domain(&rule.domain)
                .ok_or_else(|| DnsPolicyError::InvalidDomain(rule.domain.clone()))?;
            if !seen.insert(domain.clone()) {
                return Err(DnsPolicyError::Conflict(domain));
            }
            let _ = rule.action;
        }
        // default_action always valid (enum)
        let _ = self.default_action;
        Ok(())
    }

    pub fn normalized_rules(&self) -> Result<Vec<(String, DomainAccessRule)>, DnsPolicyError> {
        self.validate()?;
        let mut out = Vec::new();
        for rule in &self.rules {
            let domain = normalize_domain(&rule.domain)
                .ok_or_else(|| DnsPolicyError::InvalidDomain(rule.domain.clone()))?;
            out.push((domain, rule.clone()));
        }
        Ok(out)
    }
}
