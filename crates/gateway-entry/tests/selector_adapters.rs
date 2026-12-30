mod common;

use common::{FakeEgress, MockHttpTarget, send_http_proxy_get};
use egress_load_balance::RoundRobinBalancer;
use egress_rotation::RoundRobinRotation;
use gateway_entry::{
    EgressBinding, GatewayEntry, LoadBalanceCandidateSelector, RotationCandidateSelector,
    RoutedGatewayEntryConfig,
};
use std::collections::HashMap;
use std::sync::Arc;

fn base_cfg() -> RoutedGatewayEntryConfig {
    let policy = domain_egress_policy::DomainEgressPolicy {
        rules: vec![],
        default_egress_binding_id: Some("primary".to_string()),
    };
    let mut cfg = RoutedGatewayEntryConfig::new(
        "127.0.0.1:0",
        policy,
        vec![
            EgressBinding::http_proxy("primary", "http://127.0.0.1:1"),
            EgressBinding::http_proxy("secondary", "http://127.0.0.1:1"),
        ],
    );
    cfg.failover = Some(gateway_entry::FailoverConfig::new(HashMap::from([(
        "primary".to_string(),
        vec!["secondary".to_string()],
    )])));
    cfg
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn rotation_adapter_rotates_egress_usage() {
    let target = MockHttpTarget::start("ok");
    let primary = FakeEgress::ok_to("primary", target.addr());
    let secondary = FakeEgress::ok_to("secondary", target.addr());
    let primary_calls = primary.calls.clone();
    let secondary_calls = secondary.calls.clone();

    let mut cfg = base_cfg();
    cfg.candidate_selector = Some(Arc::new(RotationCandidateSelector::new(Arc::new(
        RoundRobinRotation::new(),
    ))));
    let mut entry = GatewayEntry::new(
        cfg,
        HashMap::from([
            ("primary".to_string(), primary),
            ("secondary".to_string(), secondary),
        ]),
    )
    .unwrap();
    entry.start().await.unwrap();

    let out1 = send_http_proxy_get(&entry.status().listen_addr, "example.com", "/");
    let out2 = send_http_proxy_get(&entry.status().listen_addr, "example.com", "/");
    assert!(out1.contains("200 OK"));
    assert!(out2.contains("200 OK"));
    assert_eq!(primary_calls.lock().unwrap().len(), 1);
    assert_eq!(secondary_calls.lock().unwrap().len(), 1);

    entry.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn load_balance_adapter_distributes_egress_usage() {
    let target = MockHttpTarget::start("ok");
    let primary = FakeEgress::ok_to("primary", target.addr());
    let secondary = FakeEgress::ok_to("secondary", target.addr());
    let primary_calls = primary.calls.clone();
    let secondary_calls = secondary.calls.clone();

    let mut cfg = base_cfg();
    cfg.candidate_selector = Some(Arc::new(LoadBalanceCandidateSelector::new(Arc::new(
        RoundRobinBalancer::new(),
    ))));
    let mut entry = GatewayEntry::new(
        cfg,
        HashMap::from([
            ("primary".to_string(), primary),
            ("secondary".to_string(), secondary),
        ]),
    )
    .unwrap();
    entry.start().await.unwrap();

    let out1 = send_http_proxy_get(&entry.status().listen_addr, "example.com", "/");
    let out2 = send_http_proxy_get(&entry.status().listen_addr, "example.com", "/");
    assert!(out1.contains("200 OK"));
    assert!(out2.contains("200 OK"));
    assert_eq!(primary_calls.lock().unwrap().len(), 1);
    assert_eq!(secondary_calls.lock().unwrap().len(), 1);

    entry.stop().await.unwrap();
}
