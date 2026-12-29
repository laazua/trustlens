#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum BindingConfigError {
    #[error("invalid field `{field}`: {reason}")]
    InvalidField { field: String, reason: String },
    #[error("duplicate binding id `{id}`")]
    DuplicateId { id: String },
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum BindingSelectionError {
    #[error("binding `{id}` not found")]
    NotFound { id: String },
    #[error("binding `{id}` is disabled")]
    Disabled { id: String },
    #[error("invalid config: {source}")]
    InvalidConfig { source: BindingConfigError },
}
