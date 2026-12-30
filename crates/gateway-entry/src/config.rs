use crate::egress::HttpProxyConnector;
use crate::health::{EndpointHealthProbe, HealthCheckerView};
use crate::model::{
    EgressBinding, EgressKind, GeoFilterConfig, HealthSchedule, RoutedGatewayEntryConfig,
};
use crate::{LoadBalanceCandidateSelector, RotationCandidateSelector};
use domain_egress_policy::{AllowlistRule, DomainEgressPolicy, TargetAllowlist};
use egress_geo_policy::{GeoNode, GeoRule};
use serde::Deserialize;
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct GatewayConfig {
    pub listen_addr: String,
    pub egresses: Vec<EgressConfig>,
    pub policy: PolicyConfig,
    #[serde(default)]
    pub allowlist: Option<AllowlistConfig>,
    #[serde(default)]
    pub failover: Option<FailoverFileConfig>,
    #[serde(default)]
    pub candidate_selector: Option<String>,
    #[serde(default)]
    pub geo_filter: Option<GeoFilterFileConfig>,
    #[serde(default)]
    pub health_check: Option<HealthCheckConfig>,
    #[serde(default)]
    pub dns_privacy: Option<dns_privacy::DnsPrivacyConfig>,
    #[serde(default)]
    pub encrypted_dns: Option<encrypted_dns::EncryptedDnsUpstreamConfig>,
    #[serde(default)]
    pub dns_runtime: Option<DnsRuntimeConfig>,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct HealthCheckConfig {
    pub interval_ms: u64,
    pub timeout_ms: u64,
    pub egress_ids: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct DnsRuntimeConfig {
    pub listen_addr: String,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct EgressConfig {
    pub id: String,
    pub kind: String,
    pub endpoint: String,
    #[serde(default = "default_enabled")]
    pub enabled: bool,
}

fn default_enabled() -> bool {
    true
}
fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct PolicyConfig {
    pub default_egress_binding_id: Option<String>,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct AllowlistConfig {
    pub rules: Vec<AllowlistRuleConfig>,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct AllowlistRuleConfig {
    pub pattern: String,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct FailoverFileConfig {
    pub candidates_by_primary: HashMap<String, Vec<String>>,
    #[serde(default = "default_true")]
    pub try_unknown: bool,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct GeoFilterFileConfig {
    pub rule: GeoRuleConfig,
    pub nodes: Vec<GeoNodeConfig>,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct GeoRuleConfig {
    pub country_code: String,
    pub region: Option<String>,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct GeoNodeConfig {
    pub id: String,
    pub country_code: String,
    pub region: Option<String>,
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
        let cfg: GatewayConfig = toml::from_str(&content).map_err(|e| ConfigError::Parse {
            reason: e.to_string(),
        })?;
        cfg.validate()?;
        Ok(cfg)
    }

    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.listen_addr.trim().is_empty() {
            return Err(ConfigError::Invalid {
                field: "listen_addr".to_string(),
                reason: "must not be empty".to_string(),
            });
        }
        if self.egresses.is_empty() {
            return Err(ConfigError::Invalid {
                field: "egresses".to_string(),
                reason: "must not be empty".to_string(),
            });
        }
        let mut seen = std::collections::HashSet::new();
        for e in &self.egresses {
            if e.id.trim().is_empty() {
                return Err(ConfigError::Invalid {
                    field: "egresses[].id".to_string(),
                    reason: "must not be empty".to_string(),
                });
            }
            if !seen.insert(e.id.clone()) {
                return Err(ConfigError::Invalid {
                    field: "egresses[].id".to_string(),
                    reason: format!("duplicate id `{}`", e.id),
                });
            }
            if e.kind != "http_proxy" {
                return Err(ConfigError::Invalid {
                    field: "egresses[].kind".to_string(),
                    reason: "only `http_proxy` is supported".to_string(),
                });
            }
            if e.endpoint.trim().is_empty() {
                return Err(ConfigError::Invalid {
                    field: "egresses[].endpoint".to_string(),
                    reason: "must not be empty".to_string(),
                });
            }
            let u = url::Url::parse(&e.endpoint).map_err(|err| ConfigError::Invalid {
                field: "egresses[].endpoint".to_string(),
                reason: format!("invalid endpoint: {err}"),
            })?;
            if u.host_str().is_none() || u.port().is_none() {
                return Err(ConfigError::Invalid {
                    field: "egresses[].endpoint".to_string(),
                    reason: "endpoint must include host and port".to_string(),
                });
            }
        }
        let egress_ids: std::collections::HashSet<&str> =
            self.egresses.iter().map(|e| e.id.as_str()).collect();
        if let Some(def) = &self.policy.default_egress_binding_id {
            if def.trim().is_empty() {
                return Err(ConfigError::Invalid {
                    field: "policy.default_egress_binding_id".to_string(),
                    reason: "must not be empty when provided".to_string(),
                });
            }
            if !self.egresses.iter().any(|e| e.id == *def && e.enabled) {
                return Err(ConfigError::Invalid {
                    field: "policy.default_egress_binding_id".to_string(),
                    reason: "must reference an enabled egress id".to_string(),
                });
            }
        } else {
            return Err(ConfigError::Invalid {
                field: "policy.default_egress_binding_id".to_string(),
                reason: "must be set".to_string(),
            });
        }

        if let Some(al) = &self.allowlist {
            if al.rules.is_empty() {
                return Err(ConfigError::Invalid {
                    field: "allowlist.rules".to_string(),
                    reason: "must not be empty".to_string(),
                });
            }
            for r in &al.rules {
                if r.pattern.trim().is_empty() {
                    return Err(ConfigError::Invalid {
                        field: "allowlist.rules[].pattern".to_string(),
                        reason: "must not be empty".to_string(),
                    });
                }
            }
        }

        if let Some(fo) = &self.failover {
            if fo.candidates_by_primary.is_empty() {
                return Err(ConfigError::Invalid {
                    field: "failover.candidates_by_primary".to_string(),
                    reason: "must not be empty".to_string(),
                });
            }
            for (primary, candidates) in &fo.candidates_by_primary {
                if primary.trim().is_empty() || !egress_ids.contains(primary.as_str()) {
                    return Err(ConfigError::Invalid {
                        field: "failover.candidates_by_primary".to_string(),
                        reason: format!("unknown primary egress id `{primary}`"),
                    });
                }
                if candidates.is_empty() {
                    return Err(ConfigError::Invalid {
                        field: "failover.candidates_by_primary".to_string(),
                        reason: "candidate list must not be empty".to_string(),
                    });
                }
                for c in candidates {
                    if c.trim().is_empty() || !egress_ids.contains(c.as_str()) {
                        return Err(ConfigError::Invalid {
                            field: "failover.candidates_by_primary".to_string(),
                            reason: format!("unknown candidate egress id `{c}`"),
                        });
                    }
                }
            }
        }

        if let Some(sel) = &self.candidate_selector {
            match sel.as_str() {
                "rotation" | "load_balance" => {}
                _ => {
                    return Err(ConfigError::Invalid {
                        field: "candidate_selector".to_string(),
                        reason: "must be `rotation` or `load_balance`".to_string(),
                    });
                }
            }
        }

        if let Some(gf) = &self.geo_filter {
            if gf.rule.country_code.trim().is_empty() {
                return Err(ConfigError::Invalid {
                    field: "geo_filter.rule.country_code".to_string(),
                    reason: "must not be empty".to_string(),
                });
            }
            if gf.nodes.is_empty() {
                return Err(ConfigError::Invalid {
                    field: "geo_filter.nodes".to_string(),
                    reason: "must not be empty".to_string(),
                });
            }
            for n in &gf.nodes {
                if n.id.trim().is_empty() || !egress_ids.contains(n.id.as_str()) {
                    return Err(ConfigError::Invalid {
                        field: "geo_filter.nodes[].id".to_string(),
                        reason: format!("unknown egress id `{}`", n.id),
                    });
                }
                if n.country_code.trim().is_empty() {
                    return Err(ConfigError::Invalid {
                        field: "geo_filter.nodes[].country_code".to_string(),
                        reason: "must not be empty".to_string(),
                    });
                }
            }
        }
        if let Some(hc) = &self.health_check {
            if hc.interval_ms == 0 {
                return Err(ConfigError::Invalid {
                    field: "health_check.interval_ms".to_string(),
                    reason: "must be > 0".to_string(),
                });
            }
            if hc.timeout_ms == 0 {
                return Err(ConfigError::Invalid {
                    field: "health_check.timeout_ms".to_string(),
                    reason: "must be > 0".to_string(),
                });
            }
            if hc.egress_ids.is_empty() {
                return Err(ConfigError::Invalid {
                    field: "health_check.egress_ids".to_string(),
                    reason: "must not be empty".to_string(),
                });
            }
            let mut seen = std::collections::HashSet::new();
            for id in &hc.egress_ids {
                if id.trim().is_empty() {
                    return Err(ConfigError::Invalid {
                        field: "health_check.egress_ids".to_string(),
                        reason: "must not contain empty id".to_string(),
                    });
                }
                if !seen.insert(id.as_str()) {
                    return Err(ConfigError::Invalid {
                        field: "health_check.egress_ids".to_string(),
                        reason: format!("duplicate egress id `{id}`"),
                    });
                }
                if !egress_ids.contains(id.as_str()) {
                    return Err(ConfigError::Invalid {
                        field: "health_check.egress_ids".to_string(),
                        reason: format!("unknown egress id `{id}`"),
                    });
                }
            }
        }
        if let Some(dns) = &self.dns_privacy {
            dns.validate().map_err(|e| match e {
                dns_privacy::DnsPrivacyError::InvalidConfig { field, reason } => {
                    ConfigError::Invalid {
                        field: format!("dns_privacy.{field}"),
                        reason,
                    }
                }
                other => ConfigError::Invalid {
                    field: "dns_privacy".to_string(),
                    reason: other.to_string(),
                },
            })?;
        }
        if let Some(enc) = &self.encrypted_dns {
            enc.validate().map_err(|e| match e {
                encrypted_dns::EncryptedDnsError::InvalidConfig { field, reason } => {
                    ConfigError::Invalid {
                        field: format!("encrypted_dns.{field}"),
                        reason,
                    }
                }
            })?;
        }
        if let Some(dns_rt) = &self.dns_runtime {
            if dns_rt.listen_addr.trim().is_empty() {
                return Err(ConfigError::Invalid {
                    field: "dns_runtime.listen_addr".to_string(),
                    reason: "must not be empty".to_string(),
                });
            }
            dns_rt
                .listen_addr
                .parse::<std::net::SocketAddr>()
                .map_err(|e| ConfigError::Invalid {
                    field: "dns_runtime.listen_addr".to_string(),
                    reason: format!("invalid socket addr: {e}"),
                })?;
            if self.dns_privacy.is_none() {
                return Err(ConfigError::Invalid {
                    field: "dns_runtime".to_string(),
                    reason: "requires dns_privacy config".to_string(),
                });
            }
            if self.encrypted_dns.is_none() {
                return Err(ConfigError::Invalid {
                    field: "dns_runtime".to_string(),
                    reason: "requires encrypted_dns config".to_string(),
                });
            }
        }
        Ok(())
    }

    pub fn into_runtime(
        self,
    ) -> Result<
        (
            RoutedGatewayEntryConfig,
            HashMap<String, HttpProxyConnector>,
        ),
        ConfigError,
    > {
        self.validate()?;
        let egresses: Vec<EgressBinding> = self
            .egresses
            .iter()
            .map(|e| EgressBinding {
                id: e.id.clone(),
                kind: EgressKind::HttpProxy,
                endpoint: e.endpoint.clone(),
                enabled: e.enabled,
            })
            .collect();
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
        let mut cfg =
            RoutedGatewayEntryConfig::new(self.listen_addr.clone(), policy, egresses.clone());

        cfg.allowlist = self.allowlist.as_ref().map(|al| TargetAllowlist {
            rules: al
                .rules
                .iter()
                .map(|r| AllowlistRule {
                    pattern: r.pattern.clone(),
                })
                .collect(),
        });

        cfg.failover = self.failover.as_ref().map(|fo| {
            let mut m = fo.candidates_by_primary.clone();
            // keep as-is
            let mut out = crate::model::FailoverConfig::new(m.drain().collect());
            out.try_unknown = fo.try_unknown;
            out
        });

        cfg.candidate_selector = match self.candidate_selector.as_deref() {
            Some("rotation") => Some(Arc::new(RotationCandidateSelector::new(Arc::new(
                egress_rotation::RoundRobinRotation::new(),
            )))),
            Some("load_balance") => Some(Arc::new(LoadBalanceCandidateSelector::new(Arc::new(
                egress_load_balance::RoundRobinBalancer::new(),
            )))),
            _ => None,
        };

        cfg.geo_filter = self.geo_filter.as_ref().map(|gf| GeoFilterConfig {
            rule: GeoRule {
                country_code: gf.rule.country_code.clone(),
                region: gf.rule.region.clone(),
            },
            nodes: gf
                .nodes
                .iter()
                .map(|n| GeoNode {
                    id: n.id.clone(),
                    country_code: n.country_code.clone(),
                    region: n.region.clone(),
                })
                .collect(),
        });

        if let Some(hc) = &self.health_check {
            let mut endpoints = HashMap::new();
            for e in &self.egresses {
                if hc.egress_ids.iter().any(|id| id == &e.id) {
                    endpoints.insert(e.id.clone(), e.endpoint.clone());
                }
            }
            let probe = EndpointHealthProbe::new(
                endpoints,
                std::time::Duration::from_millis(hc.timeout_ms),
            );
            let checker = Arc::new(egress_health::HealthChecker::new(probe));
            let view = Arc::new(HealthCheckerView::new(checker));
            cfg.health_view = Some(view.clone());
            cfg.health_refresher = Some(view);
            cfg.health_schedule = Some(HealthSchedule {
                interval: std::time::Duration::from_millis(hc.interval_ms),
                egress_ids: hc.egress_ids.clone(),
            });
        }
        if let Some(dns_rt) = &self.dns_runtime {
            let dns_privacy = self
                .dns_privacy
                .clone()
                .ok_or_else(|| ConfigError::Invalid {
                    field: "dns_runtime".to_string(),
                    reason: "requires dns_privacy config".to_string(),
                })?;
            let enc = self
                .encrypted_dns
                .clone()
                .ok_or_else(|| ConfigError::Invalid {
                    field: "dns_runtime".to_string(),
                    reason: "requires encrypted_dns config".to_string(),
                })?;
            let matcher =
                dns_privacy::ProtectedDomainMatcher::new(&dns_privacy).map_err(|e| match e {
                    dns_privacy::DnsPrivacyError::InvalidConfig { field, reason } => {
                        ConfigError::Invalid {
                            field: format!("dns_privacy.{field}"),
                            reason,
                        }
                    }
                    other => ConfigError::Invalid {
                        field: "dns_privacy".to_string(),
                        reason: other.to_string(),
                    },
                })?;
            let policy_for_dns = cfg.policy.clone();
            let bindings_cfg = egress_binding::EgressBindingsConfig {
                bindings: egresses
                    .iter()
                    .map(|e| egress_binding::EgressBinding {
                        id: e.id.clone(),
                        kind: egress_binding::EgressKind::HttpProxy,
                        endpoint: e.endpoint.clone(),
                        enabled: e.enabled,
                    })
                    .collect(),
            };
            let transport = encrypted_dns::RealEncryptedDnsTransport::new().map_err(|_| {
                ConfigError::Invalid {
                    field: "encrypted_dns".to_string(),
                    reason: "failed to initialize tls transport".to_string(),
                }
            })?;
            let resolver = encrypted_dns::EncryptedDnsResolver::new(enc, Arc::new(transport))
                .map_err(|e| match e {
                    encrypted_dns::EncryptedDnsError::InvalidConfig { field, reason } => {
                        ConfigError::Invalid {
                            field: format!("encrypted_dns.{field}"),
                            reason,
                        }
                    }
                })?;
            let cache = Arc::new(dns_privacy::InMemoryDnsCache::new(
                std::time::Duration::from_secs(60),
            ));
            let service = dns_privacy::DnsPrivacyService::with_cache(
                matcher,
                Arc::new(policy_for_dns),
                Arc::new(bindings_cfg),
                Arc::new(resolver),
                cache,
            );
            cfg.dns_runtime = Some(crate::model::DnsRuntimeSettings {
                listen_addr: dns_rt.listen_addr.clone(),
                handler: Arc::new(service),
            });
        }

        Ok((cfg, connectors))
    }
}
