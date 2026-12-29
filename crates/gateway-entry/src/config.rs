use crate::egress::HttpProxyConnector;
use crate::model::{EgressBinding, EgressKind, RoutedGatewayEntryConfig};
use domain_egress_policy::DomainEgressPolicy;
use serde::Deserialize;
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct GatewayConfig {
    pub listen_addr: String,
    pub egresses: Vec<EgressConfig>,
    pub policy: PolicyConfig,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct EgressConfig {
    pub id: String,
    pub kind: String,
    pub endpoint: String,
    #[serde(default = "default_enabled")]
    pub enabled: bool,
}

fn default_enabled() -> bool { true }

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct PolicyConfig {
    pub default_egress_binding_id: Option<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("failed to read config `{path}`: {reason}")]
    Read { path: String, reason: String },
    #[error("failed to parse config: {reason}")]
    Parse { reason: String },
    #[error("invalid config `{field}`: {reason}")]
    Invalid { field: String, reason: String },
}

impl GatewayConfig {
    pub fn load(path: impl AsRef<Path>) -> Result<Self, ConfigError> {
        let path_ref = path.as_ref();
        let content = std::fs::read_to_string(path_ref).map_err(|e| ConfigError::Read {
            path: path_ref.display().to_string(),
            reason: e.to_string(),
        })?;
        let cfg: GatewayConfig = toml::from_str(&content).map_err(|e| ConfigError::Parse { reason: e.to_string() })?;
        cfg.validate()?;
        Ok(cfg)
    }

    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.listen_addr.trim().is_empty() {
            return Err(ConfigError::Invalid { field: "listen_addr".to_string(), reason: "must not be empty".to_string() });
        }
        if self.egresses.is_empty() {
            return Err(ConfigError::Invalid { field: "egresses".to_string(), reason: "must not be empty".to_string() });
        }
        let mut seen = std::collections::HashSet::new();
        for e in &self.egresses {
            if e.id.trim().is_empty() {
                return Err(ConfigError::Invalid { field: "egresses[].id".to_string(), reason: "must not be empty".to_string() });
            }
            if !seen.insert(e.id.clone()) {
                return Err(ConfigError::Invalid { field: "egresses[].id".to_string(), reason: format!("duplicate id `{}`", e.id) });
            }
            if e.kind != "http_proxy" {
                return Err(ConfigError::Invalid { field: "egresses[].kind".to_string(), reason: "only `http_proxy` is supported".to_string() });
            }
            if e.endpoint.trim().is_empty() {
                return Err(ConfigError::Invalid { field: "egresses[].endpoint".to_string(), reason: "must not be empty".to_string() });
            }
            // validate endpoint URL
            let u = url::Url::parse(&e.endpoint).map_err(|err| ConfigError::Invalid { field: "egresses[].endpoint".to_string(), reason: format!("invalid endpoint: {err}") })?;
            if u.host_str().is_none() || u.port().is_none() {
                return Err(ConfigError::Invalid { field: "egresses[].endpoint".to_string(), reason: "endpoint must include host and port".to_string() });
            }
        }
        if let Some(def) = &self.policy.default_egress_binding_id {
            if def.trim().is_empty() {
                return Err(ConfigError::Invalid { field: "policy.default_egress_binding_id".to_string(), reason: "must not be empty when provided".to_string() });
            }
            if !self.egresses.iter().any(|e| e.id == *def && e.enabled) {
                return Err(ConfigError::Invalid { field: "policy.default_egress_binding_id".to_string(), reason: "must reference an enabled egress id".to_string() });
            }
        } else {
            // no default means no routable path; fail closed
            return Err(ConfigError::Invalid { field: "policy.default_egress_binding_id".to_string(), reason: "must be set".to_string() });
        }
        Ok(())
    }

    pub fn into_runtime(self) -> Result<(RoutedGatewayEntryConfig, HashMap<String, HttpProxyConnector>), ConfigError> {
        self.validate()?;
        let egresses: Vec<EgressBinding> = self.egresses.iter().map(|e| EgressBinding {
            id: e.id.clone(),
            kind: EgressKind::HttpProxy,
            endpoint: e.endpoint.clone(),
            enabled: e.enabled,
        }).collect();
        let mut connectors = HashMap::new();
        for e in &self.egresses {
            if e.enabled {
                connectors.insert(e.id.clone(), HttpProxyConnector::new(e.endpoint.clone()));
            }
        }
        let policy = DomainEgressPolicy {
            rules: vec![],
            default_egress_binding_id: self.policy.default_egress_binding_id.clone(),
        };
        let cfg = RoutedGatewayEntryConfig::new(self.listen_addr.clone(), policy, egresses);
        Ok((cfg, connectors))
    }
}
