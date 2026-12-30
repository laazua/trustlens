mod common;

use common::{FakeEgress, MockHttpTarget, send_http_proxy_get};
use domain_egress_policy::{AllowlistRule, TargetAllowlist};
use gateway_entry::{
    AuditOutcome, AuditSink, EgressBinding, GatewayEntry, InMemoryAuditStore,
    RoutedGatewayEntryConfig,
};
use std::collections::HashMap;

fn cfg() -> RoutedGatewayEntryConfig {
    let policy = domain_egress_policy::DomainEgressPolicy {
        rules: vec![],
        default_egress_binding_id: Some("egress-1".to_string()),
    };
    RoutedGatewayEntryConfig::new(
        "127.0.0.1:0",
        policy,
        vec![EgressBinding::http_proxy("egress-1", "http://127.0.0.1:1")],
    )
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn allowed_request_is_audited() {
    let target = MockHttpTarget::start("ok");
    let mut connectors = HashMap::new();
    connectors.insert(
        "egress-1".to_string(),
        FakeEgress::ok_to("egress-1", target.addr()),
    );
    let store = InMemoryAuditStore::new(100);
    let mut entry = GatewayEntry::with_audit_sink(cfg(), connectors, store.clone()).unwrap();
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();

    let out = send_http_proxy_get(&addr, "example.com", "/");
    assert!(out.contains("200 OK"));

    let recs = store.snapshot();
    assert_eq!(recs.len(), 1);
    assert_eq!(recs[0].outcome, AuditOutcome::Allowed);
    assert_eq!(recs[0].domain, "example.com");
    assert_eq!(recs[0].egress_id.as_deref(), Some("egress-1"));
    entry.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn denied_and_failed_are_audited() {
    // denied by allowlist
    let target = MockHttpTarget::start("nope");
    let mut connectors = HashMap::new();
    connectors.insert(
        "egress-1".to_string(),
        FakeEgress::ok_to("egress-1", target.addr()),
    );
    let mut cfg = cfg();
    cfg.allowlist = Some(TargetAllowlist {
        rules: vec![AllowlistRule {
            pattern: "allowed.example".to_string(),
        }],
    });
    let store = InMemoryAuditStore::new(100);
    let mut entry = GatewayEntry::with_audit_sink(cfg, connectors, store.clone()).unwrap();
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();
    let out = send_http_proxy_get(&addr, "blocked.example", "/");
    assert!(out.contains("403"));
    entry.stop().await.unwrap();

    let recs = store.snapshot();
    assert_eq!(recs.len(), 1);
    assert_eq!(recs[0].outcome, AuditOutcome::Denied);
    assert_eq!(recs[0].domain, "blocked.example");
    assert!(recs[0].reason.contains("not in allowlist"));

    // failed by tunnel
    let mut connectors2 = HashMap::new();
    connectors2.insert("egress-1".to_string(), FakeEgress::failing("egress-1"));
    let store2 = InMemoryAuditStore::new(100);
    let mut entry2 = GatewayEntry::with_audit_sink(cfg2(), connectors2, store2.clone()).unwrap();
    entry2.start().await.unwrap();
    let addr2 = entry2.status().listen_addr.clone();
    let out2 = send_http_proxy_get(&addr2, "example.com", "/");
    assert!(out2.contains("502"));
    entry2.stop().await.unwrap();

    let recs2 = store2.snapshot();
    assert_eq!(recs2.len(), 1);
    assert_eq!(recs2[0].outcome, AuditOutcome::Failed);
    assert_eq!(recs2[0].egress_id.as_deref(), Some("egress-1"));
}

fn cfg2() -> RoutedGatewayEntryConfig {
    cfg()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn audit_does_not_leak_sensitive_values() {
    let mut connectors = HashMap::new();
    connectors.insert("egress-1".to_string(), FakeEgress::failing("egress-1"));
    let store = InMemoryAuditStore::new(100);
    let mut entry = GatewayEntry::with_audit_sink(cfg(), connectors, store.clone()).unwrap();
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();
    let _ = send_http_proxy_get(&addr, "example.com", "/");
    entry.stop().await.unwrap();

    let recs = store.snapshot();
    assert_eq!(recs.len(), 1);
    let r = format!("{:?}", recs[0]);
    assert!(!r.to_lowercase().contains("password"));
    assert!(!r.to_lowercase().contains("authorization"));
    assert!(!r.to_lowercase().contains("cookie"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn bounded_store_keeps_recent_records() {
    let store = InMemoryAuditStore::new(2);
    for i in 0..3 {
        store.record(gateway_entry::EgressAuditRecord::new(
            format!("d{i}.example"),
            AuditOutcome::Denied,
            "r",
            None,
        ));
    }
    let recs = store.snapshot();
    assert_eq!(recs.len(), 2);
    assert_eq!(recs[0].domain, "d1.example");
    assert_eq!(recs[1].domain, "d2.example");
}
