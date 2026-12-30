use crate::model::{EgressHealthCheckResult, EgressHealthStatus};
use crate::probe::EgressHealthProbe;
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

pub struct HealthChecker<P: EgressHealthProbe> {
    probe: P,
    last: Mutex<HashMap<String, EgressHealthCheckResult>>,
}

impl<P: EgressHealthProbe> HealthChecker<P> {
    pub fn new(probe: P) -> Self {
        Self {
            probe,
            last: Mutex::new(HashMap::new()),
        }
    }

    pub async fn check(&self, egress_id: &str) -> EgressHealthCheckResult {
        let start = Instant::now();
        let outcome = self.probe.probe(egress_id).await;
        let latency_ms = start.elapsed().as_millis() as u64;
        let checked_at_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
        let (status, reason) = match outcome {
            Ok(()) => (EgressHealthStatus::Healthy, None),
            Err(msg) => (EgressHealthStatus::Unhealthy, Some(sanitize_reason(&msg))),
        };
        let result = EgressHealthCheckResult {
            egress_id: egress_id.to_string(),
            status,
            latency_ms: Some(latency_ms),
            reason,
            checked_at_ms,
        };
        self.last
            .lock()
            .unwrap()
            .insert(egress_id.to_string(), result.clone());
        result
    }

    pub fn last_result(&self, egress_id: &str) -> EgressHealthCheckResult {
        self.last
            .lock()
            .unwrap()
            .get(egress_id)
            .cloned()
            .unwrap_or(EgressHealthCheckResult {
                egress_id: egress_id.to_string(),
                status: EgressHealthStatus::Unknown,
                latency_ms: None,
                reason: None,
                checked_at_ms: 0,
            })
    }
}

fn sanitize_reason(msg: &str) -> String {
    let lower = msg.to_lowercase();
    if lower.contains("password")
        || lower.contains("authorization")
        || lower.contains("cookie")
        || lower.contains("secret")
    {
        return "probe failed".to_string();
    }
    // keep it short/non-sensitive
    let trimmed = msg.trim();
    if trimmed.is_empty() {
        "probe failed".to_string()
    } else {
        trimmed.chars().take(200).collect()
    }
}
