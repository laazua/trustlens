pub mod allowlist;
pub mod error;
pub mod model;
pub mod resolver;
pub mod selector;
pub mod validate;

pub use allowlist::{AllowlistDecision, AllowlistRule, TargetAllowlist};
pub use error::{DomainPolicyConfigError, DomainResolutionError};
pub use model::{
    DomainEgressPolicy, DomainEgressRule, EgressResolution, MatchKind, SelectionRequest,
    SelectionResult,
};
pub use resolver::DomainPolicyResolver;
pub use selector::EgressSelector;
