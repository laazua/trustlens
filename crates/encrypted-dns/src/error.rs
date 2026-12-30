#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum EncryptedDnsError {
    #[error("invalid config field `{field}`: {reason}")]
    InvalidConfig { field: String, reason: String },
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TransportError {
    #[error("transport failure")]
    TransportFailure,
    #[error("identity verification failed")]
    IdentityVerificationFailed,
    #[error("timeout")]
    Timeout,
    #[error("invalid response")]
    InvalidResponse,
}
