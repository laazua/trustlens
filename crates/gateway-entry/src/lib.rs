pub mod adapters;
pub mod audit;
pub mod config;
pub mod egress;
pub mod entry;
pub mod model;
pub mod proxy;
pub mod validate;

pub use adapters::{LoadBalanceCandidateSelector, RotationCandidateSelector};
pub use audit::{AuditOutcome, AuditSink, EgressAuditRecord, InMemoryAuditStore, NoopAuditSink};
pub use config::{ConfigError, GatewayConfig};
pub use egress::{BoxedTunnel, EgressConnector, HttpProxyConnector};
pub use entry::GatewayEntry;
pub use model::{
    CandidateSelector, EgressBinding, EgressHealthState, EgressKind, EntryError, EntryState,
    FailoverConfig, ForwardingError, GatewayEntryConfig, GatewayEntryStatus, GeoFilterConfig,
    HealthView, RoutedGatewayEntryConfig, TargetAddr,
};
