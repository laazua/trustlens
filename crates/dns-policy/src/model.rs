use serde::{Deserialize, Serialize};
use std::net::IpAddr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DnsPolicyAction {
    Allow,
    Block,
    Custom,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DnsPolicyRule {
    pub domain: String,
    pub action: DnsPolicyAction,
    #[serde(default)]
    pub custom_addresses: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DnsPolicyDecision {
    pub domain: String,
    pub matched: bool,
    pub action: DnsPolicyAction,
    pub reason: String,
    pub custom_addresses: Vec<IpAddr>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DomainAccessAction {
    Allow,
    Deny,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DomainAccessRule {
    pub domain: String,
    pub action: DomainAccessAction,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DomainAccessPolicy {
    pub default_action: DomainAccessAction,
    #[serde(default)]
    pub rules: Vec<DomainAccessRule>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DomainAccessDecision {
    pub domain: String,
    pub matched: bool,
    pub action: DomainAccessAction,
    pub reason: String,
}
