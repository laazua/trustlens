mod common;

use common::{MockHttpTarget, send_http_proxy_get};
use domain_egress_policy::{AllowlistRule, TargetAllowlist};
use gateway_entry::{EgressBinding, GatewayEntry, RoutedGatewayEntryConfig};
use std::collections::HashMap;

fn cfg_with_allowlist(allowlist: Option<TargetAllowlist>) -> RoutedGatewayEntryConfig {
    let policy = domain_egress_policy::DomainEgressPolicy {
        rules: vec![],
        default_egress_binding_id: Some("egress-1".to_string()),
    };
    let mut cfg = RoutedGatewayEntryConfig::new(
        "127.0.0.1:0",
        policy,
        vec![EgressBinding::http_proxy("egress-1", "http://127.0.0.1:1")],
    );
    cfg.allowlist = allowlist;
    cfg
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn allowlisted_target_is_forwarded() {
    let target = MockHttpTarget::start("ok-allowed");
    let mut connectors = HashMap::new();
    connectors.insert(
        "egress-1".to_string(),
        common::FakeEgress::ok_to("egress-1", target.addr()),
    );
    let cfg = cfg_with_allowlist(Some(TargetAllowlist {
        rules: vec![AllowlistRule {
            pattern: "allowed.example".to_string(),
        }],
    }));
    let mut entry = GatewayEntry::new(cfg, connectors).unwrap();
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();

    let out = send_http_proxy_get(&addr, "allowed.example", "/");
    assert!(out.contains("200 OK"));
    assert!(out.contains("ok-allowed"));
    entry.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn non_allowlisted_target_is_denied_without_forwarding() {
    let target = MockHttpTarget::start("should-not-see");
    let mut connectors = HashMap::new();
    connectors.insert(
        "egress-1".to_string(),
        common::FakeEgress::ok_to("egress-1", target.addr()),
    );
    let cfg = cfg_with_allowlist(Some(TargetAllowlist {
        rules: vec![AllowlistRule {
            pattern: "allowed.example".to_string(),
        }],
    }));
    let mut entry = GatewayEntry::new(cfg, connectors).unwrap();
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();

    let out = send_http_proxy_get(&addr, "blocked.example", "/");
    assert!(out.contains("403"), "must deny: {out}");
    assert!(out.to_lowercase().contains("allowlist") || out.contains("not allowed"));

    // target must not be hit
    std::thread::sleep(std::time::Duration::from_millis(100));
    assert_eq!(
        target.requests.lock().unwrap().len(),
        0,
        "must not forward to non-allowlisted target"
    );

    entry.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn empty_allowlist_denies_all() {
    let target = MockHttpTarget::start("nope");
    let mut connectors = HashMap::new();
    connectors.insert(
        "egress-1".to_string(),
        common::FakeEgress::ok_to("egress-1", target.addr()),
    );
    let cfg = cfg_with_allowlist(Some(TargetAllowlist { rules: vec![] }));
    let mut entry = GatewayEntry::new(cfg, connectors).unwrap();
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();

    let out = send_http_proxy_get(&addr, "example.com", "/");
    assert!(out.contains("403"));
    assert_eq!(target.requests.lock().unwrap().len(), 0);
    entry.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn no_allowlist_config_keeps_existing_behavior() {
    let target = MockHttpTarget::start("ok-no-allowlist");
    let mut connectors = HashMap::new();
    connectors.insert(
        "egress-1".to_string(),
        common::FakeEgress::ok_to("egress-1", target.addr()),
    );
    let cfg = cfg_with_allowlist(None); // 未启用
    let mut entry = GatewayEntry::new(cfg, connectors).unwrap();
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();

    let out = send_http_proxy_get(&addr, "any.example.com", "/");
    assert!(out.contains("200 OK"));
    assert!(out.contains("ok-no-allowlist"));
    entry.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn deny_reason_is_actionable_without_leaking_secrets() {
    let target = MockHttpTarget::start("nope");
    let mut connectors = HashMap::new();
    connectors.insert(
        "egress-1".to_string(),
        common::FakeEgress::ok_to("egress-1", target.addr()),
    );
    let cfg = cfg_with_allowlist(Some(TargetAllowlist {
        rules: vec![AllowlistRule {
            pattern: "allowed.example".to_string(),
        }],
    }));
    let mut entry = GatewayEntry::new(cfg, connectors).unwrap();
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();

    let out = send_http_proxy_get(&addr, "blocked.example", "/");
    assert!(out.contains("403"));
    assert!(out.to_lowercase().contains("allowlist") || out.to_lowercase().contains("not allowed"));
    assert!(!out.to_lowercase().contains("password"));
    assert!(!out.to_lowercase().contains("authorization"));
    entry.stop().await.unwrap();
}
