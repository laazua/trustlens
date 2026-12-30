#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DnsPrivacyError {
    #[error("invalid config field `{field}`: {reason}")]
    InvalidConfig { field: String, reason: String },
    #[error("invalid dns query")]
    InvalidQuery,
    #[error("unsupported dns record type")]
    UnsupportedQueryType,
    #[error("no egress binding for protected domain")]
    NoEgressBinding,
    #[error("egress unavailable")]
    EgressUnavailable,
    #[error("dns resolve failed")]
    ResolveFailed,
    #[error("invalid policy")]
    InvalidPolicy,
}
