#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ChannelConfigError {
    #[error("invalid config `{field}`: {reason}")]
    InvalidField { field: String, reason: String },
    #[error("duplicate channel id `{channel_id}`")]
    DuplicateChannelId { channel_id: String },
    #[error("duplicate listen addr `{listen_addr}`")]
    DuplicateListenAddr { listen_addr: String },
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ChannelRuntimeError {
    #[error("channel `{channel_id}` start failed: {reason}")]
    StartFailed { channel_id: String, reason: String },
    #[error("channel `{channel_id}` stop failed: {reason}")]
    StopFailed { channel_id: String, reason: String },
    #[error("channel `{channel_id}` not found")]
    NotFound { channel_id: String },
}
