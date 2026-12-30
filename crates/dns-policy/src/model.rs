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
