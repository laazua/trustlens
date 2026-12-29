use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProxyEndpoint {
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetResource {
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessRequest {
    pub proxy: ProxyEndpoint,
    pub target: TargetResource,
    pub timeout: Duration,
    pub max_response_bytes: usize,
}

impl AccessRequest {
    pub fn new(proxy: impl Into<String>, target: impl Into<String>) -> Self {
        Self {
            proxy: ProxyEndpoint { url: proxy.into() },
            target: TargetResource { url: target.into() },
            timeout: Duration::from_secs(30),
            max_response_bytes: 10 * 1024 * 1024,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessResult {
    pub status_code: u16,
    pub body: Vec<u8>,
    pub final_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AccessError {
    #[error("invalid input `{field}`: {reason}")]
    InvalidInput { field: String, reason: String },
    #[error("proxy failure via {proxy}: {reason}")]
    ProxyFailure { proxy: String, reason: String },
    #[error("target failure for {target}: {reason}")]
    TargetFailure { target: String, reason: String },
    #[error("response too large: limit {limit_bytes} bytes")]
    ResponseTooLarge { limit_bytes: usize },
}
