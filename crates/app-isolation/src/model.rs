use domain_egress_policy::DomainEgressPolicy;
use gateway_entry::EgressBinding;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApplicationIsolationChannelConfig {
    pub channel_id: String,
    pub listen_addr: String,
    pub policy: DomainEgressPolicy,
    pub egresses: Vec<EgressBinding>,
    pub max_connections: usize,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppIsolationConfig {
    pub channels: Vec<ApplicationIsolationChannelConfig>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChannelState {
    Starting,
    Running,
    Stopped,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelRuntimeState {
    pub channel_id: String,
    pub state: ChannelState,
    pub listen_addr: String,
    pub last_error: Option<String>,
}
