mod common;

use common::{FakeEgress, MockHttpTarget, send_http_proxy_get};
use gateway_entry::{CandidateSelector, EgressBinding, GatewayEntry, RoutedGatewayEntryConfig};
use std::collections::HashMap;
use std::sync::Arc;

struct ReverseSelector;
impl CandidateSelector for ReverseSelector {
    fn select(&self, _primary: &str, candidates: &[String]) -> Vec<String> {
        let mut v = candidates.to_vec();
        v.reverse();
        v
    }
}

struct EmptySelector;
impl CandidateSelector for EmptySelector {
    fn select(&self, _primary: &str, _candidates: &[String]) -> Vec<String> {
        Vec::new()
    }
}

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
async fn selector_reorders_candidates() {
    let target = MockHttpTarget::start("ok");
    let primary = FakeEgress::ok_to("primary", target.addr());
    let secondary = FakeEgress::ok_to("secondary", target.addr());
    let primary_calls = primary.calls.clone();
    let secondary_calls = secondary.calls.clone();

    let mut cfg = base_cfg();
    cfg.candidate_selector = Some(Arc::new(ReverseSelector));
    let mut entry = GatewayEntry::new(
        cfg,
        HashMap::from([
            ("primary".to_string(), primary),
            ("secondary".to_string(), secondary),
        ]),
    )
    .unwrap();
    entry.start().await.unwrap();

    let out = send_http_proxy_get(&entry.status().listen_addr, "example.com", "/");
    assert!(out.contains("200 OK"));
    assert!(primary_calls.lock().unwrap().is_empty());
    assert_eq!(secondary_calls.lock().unwrap().len(), 1);

    entry.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn default_without_selector_keeps_primary() {
    let target = MockHttpTarget::start("ok");
    let primary = FakeEgress::ok_to("primary", target.addr());
    let secondary = FakeEgress::ok_to("secondary", target.addr());
    let primary_calls = primary.calls.clone();
    let secondary_calls = secondary.calls.clone();

    let cfg = base_cfg();
    let mut entry = GatewayEntry::new(
        cfg,
        HashMap::from([
            ("primary".to_string(), primary),
            ("secondary".to_string(), secondary),
        ]),
    )
    .unwrap();
    entry.start().await.unwrap();

    let out = send_http_proxy_get(&entry.status().listen_addr, "example.com", "/");
    assert!(out.contains("200 OK"));
    assert_eq!(primary_calls.lock().unwrap().len(), 1);
    assert!(secondary_calls.lock().unwrap().is_empty());

    entry.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn empty_selector_result_fails_closed() {
    let target = MockHttpTarget::start("ok");
    let primary = FakeEgress::ok_to("primary", target.addr());
    let secondary = FakeEgress::ok_to("secondary", target.addr());
    let primary_calls = primary.calls.clone();
    let secondary_calls = secondary.calls.clone();

    let mut cfg = base_cfg();
    cfg.candidate_selector = Some(Arc::new(EmptySelector));
    let mut entry = GatewayEntry::new(
        cfg,
        HashMap::from([
            ("primary".to_string(), primary),
            ("secondary".to_string(), secondary),
        ]),
    )
    .unwrap();
    entry.start().await.unwrap();

    let out = send_http_proxy_get(&entry.status().listen_addr, "example.com", "/");
    assert!(out.contains("502 Bad Gateway") || out.contains("502"));
    assert!(primary_calls.lock().unwrap().is_empty());
    assert!(secondary_calls.lock().unwrap().is_empty());

    entry.stop().await.unwrap();
}
