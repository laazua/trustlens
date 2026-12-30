mod common;

use common::{FakeEgress, MockHttpTarget, send_http_proxy_get};
use egress_geo_policy::{GeoNode, GeoRule};
use gateway_entry::{EgressBinding, GatewayEntry, GeoFilterConfig, RoutedGatewayEntryConfig};
use std::collections::HashMap;

fn base_cfg() -> RoutedGatewayEntryConfig {
    let policy = domain_egress_policy::DomainEgressPolicy {
        rules: vec![],
        default_egress_binding_id: Some("us-egress".to_string()),
    };
    let mut cfg = RoutedGatewayEntryConfig::new(
        "127.0.0.1:0",
        policy,
        vec![
            EgressBinding::http_proxy("us-egress", "http://127.0.0.1:1"),
            EgressBinding::http_proxy("jp-egress", "http://127.0.0.1:1"),
        ],
    );
    cfg.failover = Some(gateway_entry::FailoverConfig::new(HashMap::from([(
        "us-egress".to_string(),
        vec!["jp-egress".to_string()],
    )])));
    cfg
}

fn geo_cfg() -> GeoFilterConfig {
    GeoFilterConfig {
        rule: GeoRule {
            country_code: "US".to_string(),
            region: None,
        },
        nodes: vec![
            GeoNode {
                id: "us-egress".to_string(),
                country_code: "US".to_string(),
                region: None,
            },
            GeoNode {
                id: "jp-egress".to_string(),
                country_code: "JP".to_string(),
                region: None,
            },
        ],
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn geo_filter_selects_matching_egress() {
    let target = MockHttpTarget::start("ok");
    let us = FakeEgress::ok_to("us-egress", target.addr());
    let jp = FakeEgress::ok_to("jp-egress", target.addr());
    let us_calls = us.calls.clone();
    let jp_calls = jp.calls.clone();

    let mut cfg = base_cfg();
    // primary is us-egress but make selector prefer order reversed by failover+primary; geo should still allow only US
    cfg.geo_filter = Some(geo_cfg());
    let mut entry = GatewayEntry::new(
        cfg,
        HashMap::from([("us-egress".to_string(), us), ("jp-egress".to_string(), jp)]),
    )
    .unwrap();
    entry.start().await.unwrap();

    let out = send_http_proxy_get(&entry.status().listen_addr, "example.com", "/");
    assert!(out.contains("200 OK"));
    assert_eq!(us_calls.lock().unwrap().len(), 1);
    assert!(jp_calls.lock().unwrap().is_empty());
    entry.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn geo_filter_no_match_fails_closed() {
    let target = MockHttpTarget::start("ok");
    let us = FakeEgress::ok_to("us-egress", target.addr());
    let jp = FakeEgress::ok_to("jp-egress", target.addr());
    let us_calls = us.calls.clone();
    let jp_calls = jp.calls.clone();

    let mut cfg = base_cfg();
    cfg.geo_filter = Some(GeoFilterConfig {
        rule: GeoRule {
            country_code: "DE".to_string(),
            region: None,
        },
        nodes: vec![
            GeoNode {
                id: "us-egress".to_string(),
                country_code: "US".to_string(),
                region: None,
            },
            GeoNode {
                id: "jp-egress".to_string(),
                country_code: "JP".to_string(),
                region: None,
            },
        ],
    });
    let mut entry = GatewayEntry::new(
        cfg,
        HashMap::from([("us-egress".to_string(), us), ("jp-egress".to_string(), jp)]),
    )
    .unwrap();
    entry.start().await.unwrap();

    let out = send_http_proxy_get(&entry.status().listen_addr, "example.com", "/");
    assert!(out.contains("502"));
    assert!(us_calls.lock().unwrap().is_empty());
    assert!(jp_calls.lock().unwrap().is_empty());
    entry.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn no_geo_filter_keeps_default_behavior() {
    let target = MockHttpTarget::start("ok");
    let us = FakeEgress::ok_to("us-egress", target.addr());
    let jp = FakeEgress::ok_to("jp-egress", target.addr());
    let us_calls = us.calls.clone();

    let cfg = base_cfg(); // no geo_filter
    let mut entry = GatewayEntry::new(
        cfg,
        HashMap::from([("us-egress".to_string(), us), ("jp-egress".to_string(), jp)]),
    )
    .unwrap();
    entry.start().await.unwrap();

    let out = send_http_proxy_get(&entry.status().listen_addr, "example.com", "/");
    assert!(out.contains("200 OK"));
    assert_eq!(us_calls.lock().unwrap().len(), 1);
    entry.stop().await.unwrap();
}
