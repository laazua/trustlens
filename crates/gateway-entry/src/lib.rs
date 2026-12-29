pub mod adapters;
pub mod audit;
pub mod egress;
pub mod entry;
pub mod model;
pub mod proxy;
pub mod validate;

pub use adapters::{LoadBalanceCandidateSelector, RotationCandidateSelector};
pub use egress::{BoxedTunnel, EgressConnector};
pub use entry::GatewayEntry;
pub use model::{
    CandidateSelector, EgressBinding, EgressHealthState, EgressKind, EntryError, EntryState, FailoverConfig, GeoFilterConfig,
    ForwardingError, GatewayEntryConfig, GatewayEntryStatus, HealthView, RoutedGatewayEntryConfig,
    TargetAddr,
};
pub use audit::{AuditOutcome, AuditSink, EgressAuditRecord, InMemoryAuditStore, NoopAuditSink};
