#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EgressHealthStatus {
    Healthy,
    Unhealthy,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EgressHealthCheckResult {
    pub egress_id: String,
    pub status: EgressHealthStatus,
    pub latency_ms: Option<u64>,
    pub reason: Option<String>,
    pub checked_at_ms: u64,
}
