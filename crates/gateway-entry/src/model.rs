use std::fmt;
use std::future::Future;
use std::net::SocketAddr;
use std::pin::Pin;
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GatewayEntryConfig {
    pub listen_addr: String,
    pub egress: EgressBinding,
    pub max_connections: usize,
}

impl GatewayEntryConfig {
    pub fn new(listen_addr: impl Into<String>, egress: EgressBinding) -> Self {
        Self {
            listen_addr: listen_addr.into(),
            egress,
            max_connections: 128,
        }
    }

    pub fn try_from_egress_binding(
        listen_addr: impl Into<String>,
        egress: egress_binding::EgressBinding,
    ) -> Result<Self, crate::model::EntryError> {
        let egress = EgressBinding::try_from(egress)?;
        Ok(Self::new(listen_addr, egress))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EgressHealthState {
    Healthy,
    Unhealthy,
    Unknown,
}

pub trait HealthView: Send + Sync {
    fn health_status(&self, egress_id: &str) -> EgressHealthState;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HealthSchedule {
    pub interval: Duration,
    pub egress_ids: Vec<String>,
}

pub trait HealthRefresher: Send + Sync {
    fn refresh<'a>(
        &'a self,
        egress_ids: &'a [String],
    ) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>>;
}

pub trait CandidateSelector: Send + Sync {
    fn select(&self, primary: &str, candidates: &[String]) -> Vec<String>;
}

#[derive(Clone)]
pub struct DnsRuntimeSettings {
    pub listen_addr: String,
    pub handler: std::sync::Arc<dyn DnsQueryHandler>,
}

impl std::fmt::Debug for DnsRuntimeSettings {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DnsRuntimeSettings")
            .field("listen_addr", &self.listen_addr)
            .finish_non_exhaustive()
    }
}

pub trait DnsQueryHandler: Send + Sync {
    fn handle(
        &self,
        query: &dns_privacy::DnsQuery,
    ) -> Result<dns_privacy::DnsOutcome, dns_privacy::DnsPrivacyError>;
}

impl DnsQueryHandler for dns_privacy::DnsPrivacyService {
    fn handle(
        &self,
        query: &dns_privacy::DnsQuery,
    ) -> Result<dns_privacy::DnsOutcome, dns_privacy::DnsPrivacyError> {
        dns_privacy::DnsPrivacyService::handle_query(self, query)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeoFilterConfig {
    pub rule: egress_geo_policy::GeoRule,
    pub nodes: Vec<egress_geo_policy::GeoNode>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FailoverConfig {
    pub candidates_by_primary: std::collections::HashMap<String, Vec<String>>,
    pub try_unknown: bool,
}

impl Default for FailoverConfig {
    fn default() -> Self {
        Self {
            candidates_by_primary: std::collections::HashMap::new(),
            try_unknown: true,
        }
    }
}

impl FailoverConfig {
    pub fn new(candidates_by_primary: std::collections::HashMap<String, Vec<String>>) -> Self {
        Self {
            candidates_by_primary,
            try_unknown: true,
        }
    }
}

#[derive(Clone)]
pub struct RoutedGatewayEntryConfig {
    pub listen_addr: String,
    pub policy: domain_egress_policy::DomainEgressPolicy,
    pub egresses: Vec<EgressBinding>,
    pub max_connections: usize,
    pub allowlist: Option<domain_egress_policy::TargetAllowlist>,
    pub failover: Option<FailoverConfig>,
    pub health_view: Option<std::sync::Arc<dyn HealthView>>,
    pub health_schedule: Option<HealthSchedule>,
    pub health_refresher: Option<std::sync::Arc<dyn HealthRefresher>>,
    pub candidate_selector: Option<std::sync::Arc<dyn CandidateSelector>>,
    pub geo_filter: Option<GeoFilterConfig>,
    pub dns_runtime: Option<DnsRuntimeSettings>,
}

impl std::fmt::Debug for RoutedGatewayEntryConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RoutedGatewayEntryConfig")
            .field("listen_addr", &self.listen_addr)
            .field("policy", &self.policy)
            .field("egresses", &self.egresses)
            .field("max_connections", &self.max_connections)
            .field("allowlist", &self.allowlist)
            .field("failover", &self.failover)
            .field(
                "health_view",
                &self.health_view.as_ref().map(|_| "<HealthView>"),
            )
            .field("health_schedule", &self.health_schedule)
            .field(
                "health_refresher",
                &self.health_refresher.as_ref().map(|_| "<HealthRefresher>"),
            )
            .field(
                "candidate_selector",
                &self
                    .candidate_selector
                    .as_ref()
                    .map(|_| "<CandidateSelector>"),
            )
            .field("geo_filter", &self.geo_filter)
            .field("dns_runtime", &self.dns_runtime)
            .finish()
    }
}

impl RoutedGatewayEntryConfig {
    pub fn new(
        listen_addr: impl Into<String>,
        policy: domain_egress_policy::DomainEgressPolicy,
        egresses: Vec<EgressBinding>,
    ) -> Self {
        Self {
            listen_addr: listen_addr.into(),
            policy,
            egresses,
            max_connections: 128,
            allowlist: None,
            failover: None,
            health_view: None,
            health_schedule: None,
            health_refresher: None,
            candidate_selector: None,
            geo_filter: None,
            dns_runtime: None,
        }
    }

    /// 兼容单出口场景：默认策略将所有 Domain 路由到该出口。
    pub fn single_egress(listen_addr: impl Into<String>, egress: EgressBinding) -> Self {
        let policy = domain_egress_policy::DomainEgressPolicy {
            rules: vec![],
            default_egress_binding_id: Some(egress.id.clone()),
        };
        Self::new(listen_addr, policy, vec![egress])
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EgressBinding {
    pub id: String,
    pub kind: EgressKind,
    pub endpoint: String,
    pub enabled: bool,
}

impl EgressBinding {
    pub fn http_proxy(id: impl Into<String>, endpoint: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            kind: EgressKind::HttpProxy,
            endpoint: endpoint.into(),
            enabled: true,
        }
    }
}

impl From<egress_binding::EgressKind> for EgressKind {
    fn from(value: egress_binding::EgressKind) -> Self {
        match value {
            egress_binding::EgressKind::HttpProxy => EgressKind::HttpProxy,
        }
    }
}

impl TryFrom<egress_binding::EgressBinding> for EgressBinding {
    type Error = crate::model::EntryError;

    fn try_from(value: egress_binding::EgressBinding) -> Result<Self, Self::Error> {
        let mapped = Self {
            id: value.id.clone(),
            kind: value.kind.clone().into(),
            endpoint: value.endpoint.clone(),
            enabled: value.enabled,
        };
        // 统一权威校验：委托 egress-binding
        egress_binding::validate::validate_config(&egress_binding::EgressBindingsConfig {
            bindings: vec![value.clone()],
        })
        .map_err(map_binding_config_error)?;
        if !value.enabled {
            return Err(crate::model::EntryError::InvalidConfig {
                field: "egress.enabled".to_string(),
                reason: "binding is disabled".to_string(),
            });
        }
        Ok(mapped)
    }
}

pub fn map_binding_config_error(
    err: egress_binding::BindingConfigError,
) -> crate::model::EntryError {
    match err {
        egress_binding::BindingConfigError::InvalidField { field, reason } => {
            let mapped = match field.as_str() {
                "bindings[].id" => "egress.id",
                "bindings[].endpoint" => "egress.endpoint",
                other => other,
            };
            crate::model::EntryError::InvalidConfig {
                field: mapped.to_string(),
                reason,
            }
        }
        egress_binding::BindingConfigError::DuplicateId { id } => {
            crate::model::EntryError::InvalidConfig {
                field: "egress.id".to_string(),
                reason: format!("duplicate binding id `{id}`"),
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EgressKind {
    HttpProxy,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryState {
    Starting,
    Running,
    Stopped,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GatewayEntryStatus {
    pub state: EntryState,
    pub listen_addr: String,
    pub egress_id: String,
    pub last_error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetAddr {
    pub host: String,
    pub port: u16,
}

impl TargetAddr {
    pub fn new(host: impl Into<String>, port: u16) -> Self {
        Self {
            host: host.into(),
            port,
        }
    }

    pub fn from_host_port(s: &str) -> Result<Self, String> {
        // 支持 host:port 或 [::1]:port
        if let Ok(sa) = s.parse::<SocketAddr>() {
            return Ok(Self {
                host: sa.ip().to_string(),
                port: sa.port(),
            });
        }
        let (host, port) = s
            .rsplit_once(':')
            .ok_or_else(|| "missing port".to_string())?;
        let host = host
            .trim_start_matches('[')
            .trim_end_matches(']')
            .to_string();
        if host.is_empty() {
            return Err("host is empty".to_string());
        }
        let port: u16 = port.parse().map_err(|_| "invalid port".to_string())?;
        Ok(Self { host, port })
    }
}

impl fmt::Display for TargetAddr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.host.contains(':') {
            write!(f, "[{}]:{}", self.host, self.port)
        } else {
            write!(f, "{}:{}", self.host, self.port)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum EntryError {
    #[error("invalid config `{field}`: {reason}")]
    InvalidConfig { field: String, reason: String },
    #[error("entry start failed: {reason}")]
    StartFailed { reason: String },
    #[error("entry stop failed: {reason}")]
    StopFailed { reason: String },
}

/// Kill Switch（断连阻断）策略：默认安全，禁止直连回退。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KillSwitchPolicy {
    pub enabled: bool,
    pub fallback_direct: bool,
}

impl Default for KillSwitchPolicy {
    fn default() -> Self {
        Self {
            enabled: true,
            fallback_direct: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ForwardingError {
    #[error("entry error: {reason}")]
    Entry { reason: String },
    #[error("egress `{egress_id}` error: {reason}")]
    Egress { egress_id: String, reason: String },
    #[error("target `{target}` error: {reason}")]
    Target { target: String, reason: String },
}
