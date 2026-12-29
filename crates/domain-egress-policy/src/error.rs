#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DomainPolicyConfigError {
    #[error("invalid field `{field}`: {reason}")]
    InvalidField { field: String, reason: String },
    #[error("duplicate pattern `{pattern}`")]
    DuplicatePattern { pattern: String },
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DomainResolutionError {
    #[error("no matching egress policy for domain `{domain}`")]
    NoMatch { domain: String },
    #[error("invalid domain `{domain}`: {reason}")]
    InvalidDomain { domain: String, reason: String },
    #[error("invalid policy: {source}")]
    InvalidPolicy { source: DomainPolicyConfigError },
}
