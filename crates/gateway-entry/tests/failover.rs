mod common;

use common::{FakeEgress, MockHttpTarget, send_http_proxy_get};
use gateway_entry::{
    EgressBinding, EgressHealthState, FailoverConfig, GatewayEntry, HealthView,
    RoutedGatewayEntryConfig,
};
use std::collections::HashMap;
use std::sync::Arc;

struct MapHealth {
    map: HashMap<String, EgressHealthState>,
}

impl MapHealth {
    fn new(items: Vec<(&str, EgressHealthState)>) -> Arc<Self> {
        let mut map = HashMap::new();
        for (k, v) in items {
            map.insert(k.to_string(), v);
        }
        Arc::new(Self { map })
    }
}

impl HealthView for MapHealth {
    fn health_status(&self, egress_id: &str) -> EgressHealthState {
        self.map
            .get(egress_id)
            .cloned()
            .unwrap_or(EgressHealthState::Unknown)
    }
}

fn base_cfg() -> RoutedGatewayEntryConfig {
    let policy = domain_egress_policy::DomainEgressPolicy {
        rules: vec![],
        default_egress_binding_id: Some("primary".to_string()),
    };
    RoutedGatewayEntryConfig::new(
        "127.0.0.1:0",
        policy,
        vec![
            EgressBinding::http_proxy("primary", "http://127.0.0.1:1"),
            EgressBinding::http_proxy("backup", "http://127.0.0.1:1"),
        ],
    )
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn unhealthy_primary_fails_over_to_healthy_backup() {
    let target = MockHttpTarget::start("from-backup");
    let mut connectors = HashMap::new();
    let primary = FakeEgress::ok_to("primary", target.addr());
    let backup = FakeEgress::ok_to("backup", target.addr());
    let primary_calls = primary.calls.clone();
    let backup_calls = backup.calls.clone();
    connectors.insert("primary".to_string(), primary);
    connectors.insert("backup".to_string(), backup);

    let mut cfg = base_cfg();
    let mut map = HashMap::new();
    map.insert("primary".to_string(), vec!["backup".to_string()]);
    cfg.failover = Some(FailoverConfig::new(map));
    cfg.health_view = Some(MapHealth::new(vec![
        ("primary", EgressHealthState::Unhealthy),
        ("backup", EgressHealthState::Healthy),
    ]));

    let mut entry = GatewayEntry::new(cfg, connectors).unwrap();
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();

    let out = send_http_proxy_get(&addr, "example.com", "/");
    assert!(out.contains("200 OK"));
    assert!(out.contains("from-backup"));
    assert_eq!(
        primary_calls.lock().unwrap().len(),
        0,
        "unhealthy primary must be skipped"
    );
    assert_eq!(backup_calls.lock().unwrap().len(), 1);

    entry.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn connect_failure_fails_over_to_backup() {
    let target = MockHttpTarget::start("backup-ok");
    let mut connectors = HashMap::new();
    let primary = FakeEgress::failing("primary");
    let backup = FakeEgress::ok_to("backup", target.addr());
    let backup_calls = backup.calls.clone();
    connectors.insert("primary".to_string(), primary);
    connectors.insert("backup".to_string(), backup);

    let mut cfg = base_cfg();
    let mut map = HashMap::new();
    map.insert("primary".to_string(), vec!["backup".to_string()]);
    cfg.failover = Some(FailoverConfig::new(map));
    // no health view: connect failure should trigger failover

    let mut entry = GatewayEntry::new(cfg, connectors).unwrap();
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();

    let out = send_http_proxy_get(&addr, "example.com", "/");
    assert!(out.contains("200 OK"));
    assert!(out.contains("backup-ok"));
    assert_eq!(backup_calls.lock().unwrap().len(), 1);

    entry.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn all_candidates_unavailable_fails_closed() {
    let mut connectors = HashMap::new();
    connectors.insert("primary".to_string(), FakeEgress::failing("primary"));
    connectors.insert("backup".to_string(), FakeEgress::failing("backup"));

    let mut cfg = base_cfg();
    let mut map = HashMap::new();
    map.insert("primary".to_string(), vec!["backup".to_string()]);
    cfg.failover = Some(FailoverConfig::new(map));

    let mut entry = GatewayEntry::new(cfg, connectors).unwrap();
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();

    let out = send_http_proxy_get(&addr, "example.com", "/");
    assert!(out.contains("502"));
    assert!(
        out.to_lowercase().contains("no available egress")
            || out.to_lowercase().contains("connect failed")
            || out.to_lowercase().contains("egress")
    );

    entry.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn allowlist_denied_does_not_trigger_failover() {
    let target = MockHttpTarget::start("should-not-hit");
    let mut connectors = HashMap::new();
    let primary = FakeEgress::ok_to("primary", target.addr());
    let backup = FakeEgress::ok_to("backup", target.addr());
    let primary_calls = primary.calls.clone();
    let backup_calls = backup.calls.clone();
    connectors.insert("primary".to_string(), primary);
    connectors.insert("backup".to_string(), backup);

    let mut cfg = base_cfg();
    cfg.allowlist = Some(domain_egress_policy::TargetAllowlist {
        rules: vec![domain_egress_policy::AllowlistRule {
            pattern: "allowed.example".to_string(),
        }],
    });
    let mut map = HashMap::new();
    map.insert("primary".to_string(), vec!["backup".to_string()]);
    cfg.failover = Some(FailoverConfig::new(map));

    let mut entry = GatewayEntry::new(cfg, connectors).unwrap();
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();

    let out = send_http_proxy_get(&addr, "blocked.example", "/");
    assert!(out.contains("403"));
    assert_eq!(primary_calls.lock().unwrap().len(), 0);
    assert_eq!(backup_calls.lock().unwrap().len(), 0);

    entry.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn failover_error_reason_does_not_leak_sensitive_info() {
    let mut connectors = HashMap::new();
    connectors.insert("primary".to_string(), FakeEgress::failing("primary"));
    connectors.insert("backup".to_string(), FakeEgress::failing("backup"));

    let mut cfg = base_cfg();
    let mut map = HashMap::new();
    map.insert("primary".to_string(), vec!["backup".to_string()]);
    cfg.failover = Some(FailoverConfig::new(map));

    let mut entry = GatewayEntry::new(cfg, connectors).unwrap();
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();

    let out = send_http_proxy_get(&addr, "example.com", "/");
    assert!(out.contains("502"));
    let lower = out.to_lowercase();
    assert!(!lower.contains("password"));
    assert!(!lower.contains("authorization"));
    assert!(!lower.contains("secret"));

    entry.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn all_unhealthy_fails_closed() {
    let target = MockHttpTarget::start("should-not-hit");
    let mut connectors = HashMap::new();
    let primary = FakeEgress::ok_to("primary", target.addr());
    let backup = FakeEgress::ok_to("backup", target.addr());
    let primary_calls = primary.calls.clone();
    let backup_calls = backup.calls.clone();
    connectors.insert("primary".to_string(), primary);
    connectors.insert("backup".to_string(), backup);

    let mut cfg = base_cfg();
    let mut map = HashMap::new();
    map.insert("primary".to_string(), vec!["backup".to_string()]);
    cfg.failover = Some(FailoverConfig::new(map));
    cfg.health_view = Some(MapHealth::new(vec![
        ("primary", EgressHealthState::Unhealthy),
        ("backup", EgressHealthState::Unhealthy),
    ]));

    let mut entry = GatewayEntry::new(cfg, connectors).unwrap();
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();

    let out = send_http_proxy_get(&addr, "example.com", "/");
    assert!(out.contains("502"));
    assert_eq!(primary_calls.lock().unwrap().len(), 0);
    assert_eq!(backup_calls.lock().unwrap().len(), 0);
    entry.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn unknown_used_when_no_healthy() {
    let target = MockHttpTarget::start("from-unknown");
    let mut connectors = HashMap::new();
    let primary = FakeEgress::ok_to("primary", target.addr());
    let backup = FakeEgress::ok_to("backup", target.addr());
    connectors.insert("primary".to_string(), primary);
    connectors.insert("backup".to_string(), backup);

    let mut cfg = base_cfg();
    let mut map = HashMap::new();
    map.insert("primary".to_string(), vec!["backup".to_string()]);
    cfg.failover = Some(FailoverConfig::new(map));
    cfg.health_view = Some(MapHealth::new(vec![
        ("primary", EgressHealthState::Unhealthy),
        ("backup", EgressHealthState::Unknown),
    ]));

    let mut entry = GatewayEntry::new(cfg, connectors).unwrap();
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();

    let out = send_http_proxy_get(&addr, "example.com", "/");
    assert!(out.contains("200 OK"));
    assert!(out.contains("from-unknown"));
    entry.stop().await.unwrap();
}
