use egress_health::probe::ProbeFuture;
use egress_health::{EgressHealthProbe, EgressHealthStatus, HealthChecker};
use std::collections::HashMap;
use std::sync::Mutex;

struct FakeProbe {
    results: Mutex<HashMap<String, Result<(), String>>>,
}

impl FakeProbe {
    fn new(map: Vec<(&str, Result<(), String>)>) -> Self {
        let mut m = HashMap::new();
        for (k, v) in map {
            m.insert(k.to_string(), v);
        }
        Self {
            results: Mutex::new(m),
        }
    }
}

impl EgressHealthProbe for FakeProbe {
    fn probe(&self, egress_id: &str) -> ProbeFuture<'_> {
        let r = self
            .results
            .lock()
            .unwrap()
            .get(egress_id)
            .cloned()
            .unwrap_or(Err("unknown egress".to_string()));
        Box::pin(async move { r })
    }
}

#[tokio::test]
async fn healthy_and_unhealthy_are_classified() {
    let checker = HealthChecker::new(FakeProbe::new(vec![
        ("eg-a", Ok(())),
        ("eg-b", Err("connection refused".to_string())),
    ]));

    let a = checker.check("eg-a").await;
    assert_eq!(a.status, EgressHealthStatus::Healthy);
    assert_eq!(a.egress_id, "eg-a");
    assert!(a.latency_ms.is_some());
    assert!(a.reason.is_none());

    let b = checker.check("eg-b").await;
    assert_eq!(b.status, EgressHealthStatus::Unhealthy);
    assert_eq!(b.reason.as_deref(), Some("connection refused"));
}

#[tokio::test]
async fn unknown_then_last_result_and_multi_egress_isolated() {
    let checker = HealthChecker::new(FakeProbe::new(vec![
        ("eg-a", Ok(())),
        ("eg-b", Err("timeout".to_string())),
    ]));

    let unknown = checker.last_result("eg-a");
    assert_eq!(unknown.status, EgressHealthStatus::Unknown);

    let _ = checker.check("eg-a").await;
    let _ = checker.check("eg-b").await;

    let a = checker.last_result("eg-a");
    let b = checker.last_result("eg-b");
    assert_eq!(a.status, EgressHealthStatus::Healthy);
    assert_eq!(b.status, EgressHealthStatus::Unhealthy);
}

#[tokio::test]
async fn failure_reason_does_not_leak_sensitive_info() {
    let checker = HealthChecker::new(FakeProbe::new(vec![(
        "eg-a",
        Err("authorization: Bearer secret-token password=123".to_string()),
    )]));

    let r = checker.check("eg-a").await;
    assert_eq!(r.status, EgressHealthStatus::Unhealthy);
    let reason = r.reason.unwrap_or_default().to_lowercase();
    assert!(!reason.contains("secret-token"));
    assert!(!reason.contains("password"));
    assert!(!reason.contains("authorization: bearer"));
}
