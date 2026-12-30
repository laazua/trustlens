mod common;

use common::{FakeEgress, MockHttpTarget};
use domain_egress_policy::{DomainEgressPolicy, DomainEgressRule};
use gateway_entry::{EgressBinding, GatewayEntry, RoutedGatewayEntryConfig};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpStream;

fn two_egress_config() -> (
    RoutedGatewayEntryConfig,
    HashMap<String, FakeEgress>,
    MockHttpTarget,
    MockHttpTarget,
) {
    let target_a = MockHttpTarget::start("from-a");
    let target_b = MockHttpTarget::start("from-b");
    let policy = DomainEgressPolicy {
        rules: vec![
            DomainEgressRule {
                id: "r-a".to_string(),
                pattern: "a.example".to_string(),
                egress_binding_id: "eg-a".to_string(),
            },
            DomainEgressRule {
                id: "r-b".to_string(),
                pattern: "b.example".to_string(),
                egress_binding_id: "eg-b".to_string(),
            },
        ],
        default_egress_binding_id: None,
    };
    let cfg = RoutedGatewayEntryConfig::new(
        "127.0.0.1:0",
        policy,
        vec![
            EgressBinding::http_proxy("eg-a", "http://127.0.0.1:18081"),
            EgressBinding::http_proxy("eg-b", "http://127.0.0.1:18082"),
        ],
    );
    let mut connectors = HashMap::new();
    connectors.insert(
        "eg-a".to_string(),
        FakeEgress::ok_to("eg-a", target_a.addr()),
    );
    connectors.insert(
        "eg-b".to_string(),
        FakeEgress::ok_to("eg-b", target_b.addr()),
    );
    (cfg, connectors, target_a, target_b)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn http_request_is_routed_by_domain() {
    let (cfg, connectors, _target_a, _target_b) = two_egress_config();
    let mut entry = GatewayEntry::new(cfg, connectors).unwrap();
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();

    let req_a =
        "GET http://a.example/hello HTTP/1.1\r\nHost: a.example\r\nConnection: close\r\n\r\n";
    let mut s = TcpStream::connect(&addr).unwrap();
    s.write_all(req_a.as_bytes()).unwrap();
    s.shutdown(std::net::Shutdown::Write).ok();
    let mut out = String::new();
    s.read_to_string(&mut out).unwrap();
    assert!(out.contains("200 OK"));
    assert!(out.contains("from-a"));

    let req_b =
        "GET http://b.example/hello HTTP/1.1\r\nHost: b.example\r\nConnection: close\r\n\r\n";
    let mut s = TcpStream::connect(&addr).unwrap();
    s.write_all(req_b.as_bytes()).unwrap();
    s.shutdown(std::net::Shutdown::Write).ok();
    let mut out = String::new();
    s.read_to_string(&mut out).unwrap();
    assert!(out.contains("200 OK"));
    assert!(out.contains("from-b"));

    entry.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn connect_request_is_routed_by_domain() {
    let (cfg, connectors, _target_a, _target_b) = two_egress_config();
    let mut entry = GatewayEntry::new(cfg, connectors).unwrap();
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();

    // a.example -> eg-a
    let mut s = TcpStream::connect(&addr).unwrap();
    s.write_all(b"CONNECT a.example:443 HTTP/1.1\r\nHost: a.example:443\r\n\r\n")
        .unwrap();
    let mut resp = [0u8; 1024];
    let n = s.read(&mut resp).unwrap();
    assert!(String::from_utf8_lossy(&resp[..n]).contains("200"));
    s.write_all(b"GET /ping HTTP/1.1\r\nHost: a.example\r\nConnection: close\r\n\r\n")
        .unwrap();
    let mut out = String::new();
    s.read_to_string(&mut out).unwrap();
    assert!(out.contains("from-a"));

    // b.example -> eg-b
    let mut s = TcpStream::connect(&addr).unwrap();
    s.write_all(b"CONNECT b.example:443 HTTP/1.1\r\nHost: b.example:443\r\n\r\n")
        .unwrap();
    let mut resp = [0u8; 1024];
    let n = s.read(&mut resp).unwrap();
    assert!(String::from_utf8_lossy(&resp[..n]).contains("200"));
    s.write_all(b"GET /ping HTTP/1.1\r\nHost: b.example\r\nConnection: close\r\n\r\n")
        .unwrap();
    let mut out = String::new();
    s.read_to_string(&mut out).unwrap();
    assert!(out.contains("from-b"));

    entry.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn unmatched_domain_is_rejected_fail_closed() {
    let target_a = MockHttpTarget::start("from-a");
    let policy = DomainEgressPolicy {
        rules: vec![DomainEgressRule {
            id: "r-a".to_string(),
            pattern: "a.example".to_string(),
            egress_binding_id: "eg-a".to_string(),
        }],
        default_egress_binding_id: None,
    };
    let cfg = RoutedGatewayEntryConfig::new(
        "127.0.0.1:0",
        policy,
        vec![EgressBinding::http_proxy("eg-a", "http://127.0.0.1:18081")],
    );
    let mut connectors = HashMap::new();
    connectors.insert(
        "eg-a".to_string(),
        FakeEgress::ok_to("eg-a", target_a.addr()),
    );
    let mut entry = GatewayEntry::new(cfg, connectors).unwrap();
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();

    // HTTP: 未命中域名
    let req = "GET http://c.example/nope HTTP/1.1\r\nHost: c.example\r\nConnection: close\r\n\r\n";
    let mut s = TcpStream::connect(&addr).unwrap();
    s.write_all(req.as_bytes()).unwrap();
    s.shutdown(std::net::Shutdown::Write).ok();
    let mut out = String::new();
    s.read_to_string(&mut out).unwrap();
    assert!(out.contains("403"), "expected 403, got: {out}");
    assert!(out.contains("no matching rule") || out.to_lowercase().contains("denied"));

    // CONNECT: 未命中域名
    let mut s = TcpStream::connect(&addr).unwrap();
    s.write_all(b"CONNECT c.example:443 HTTP/1.1\r\nHost: c.example:443\r\n\r\n")
        .unwrap();
    let mut resp = [0u8; 1024];
    let n = s.read(&mut resp).unwrap();
    let resp_text = String::from_utf8_lossy(&resp[..n]);
    assert!(resp_text.contains("403"), "expected 403, got: {resp_text}");

    entry.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn invalid_domain_is_rejected_fail_closed() {
    let target_a = MockHttpTarget::start("from-a");
    let policy = DomainEgressPolicy {
        rules: vec![DomainEgressRule {
            id: "r-a".to_string(),
            pattern: "a.example".to_string(),
            egress_binding_id: "eg-a".to_string(),
        }],
        default_egress_binding_id: Some("eg-a".to_string()),
    };
    let cfg = RoutedGatewayEntryConfig::new(
        "127.0.0.1:0",
        policy,
        vec![EgressBinding::http_proxy("eg-a", "http://127.0.0.1:18081")],
    );
    let mut connectors = HashMap::new();
    connectors.insert(
        "eg-a".to_string(),
        FakeEgress::ok_to("eg-a", target_a.addr()),
    );
    let mut entry = GatewayEntry::new(cfg, connectors).unwrap();
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();

    // CONNECT with empty/invalid host
    let mut s = TcpStream::connect(&addr).unwrap();
    s.write_all(b"CONNECT :443 HTTP/1.1\r\nHost: :443\r\n\r\n")
        .unwrap();
    let mut resp = [0u8; 1024];
    let n = s.read(&mut resp).unwrap();
    let resp_text = String::from_utf8_lossy(&resp[..n]);
    assert!(
        resp_text.contains("400") || resp_text.contains("403"),
        "expected rejection, got: {resp_text}"
    );

    entry.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn missing_connector_is_rejected_fail_closed() {
    let policy = DomainEgressPolicy {
        rules: vec![DomainEgressRule {
            id: "r-a".to_string(),
            pattern: "a.example".to_string(),
            egress_binding_id: "eg-a".to_string(),
        }],
        default_egress_binding_id: None,
    };
    let cfg = RoutedGatewayEntryConfig::new(
        "127.0.0.1:0",
        policy,
        vec![EgressBinding::http_proxy("eg-a", "http://127.0.0.1:18081")],
    );
    let connectors: HashMap<String, FakeEgress> = HashMap::new(); // missing
    let res = GatewayEntry::new(cfg, connectors);
    match res {
        Err(err) => {
            let msg = err.to_string();
            assert!(
                msg.contains("egress") || msg.contains("connector"),
                "unexpected: {msg}"
            );
        }
        Ok(_) => panic!("missing connector must be rejected"),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn connector_failure_is_fail_closed() {
    let policy = DomainEgressPolicy {
        rules: vec![DomainEgressRule {
            id: "r-a".to_string(),
            pattern: "a.example".to_string(),
            egress_binding_id: "eg-a".to_string(),
        }],
        default_egress_binding_id: None,
    };
    let cfg = RoutedGatewayEntryConfig::new(
        "127.0.0.1:0",
        policy,
        vec![EgressBinding::http_proxy("eg-a", "http://127.0.0.1:18081")],
    );
    let mut connectors = HashMap::new();
    connectors.insert("eg-a".to_string(), FakeEgress::failing("eg-a"));
    let mut entry = GatewayEntry::new(cfg, connectors).unwrap();
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();

    let req = "GET http://a.example/fail HTTP/1.1\r\nHost: a.example\r\nConnection: close\r\n\r\n";
    let mut s = TcpStream::connect(&addr).unwrap();
    s.write_all(req.as_bytes()).unwrap();
    s.shutdown(std::net::Shutdown::Write).ok();
    let mut out = String::new();
    s.read_to_string(&mut out).unwrap();
    assert!(
        out.contains("502") || out.contains("Bad Gateway"),
        "unexpected: {out}"
    );

    entry.stop().await.unwrap();
}

#[test]
fn config_rejects_policy_referencing_missing_egress_id() {
    let policy = DomainEgressPolicy {
        rules: vec![DomainEgressRule {
            id: "r-a".to_string(),
            pattern: "a.example".to_string(),
            egress_binding_id: "eg-missing".to_string(),
        }],
        default_egress_binding_id: None,
    };
    let cfg = RoutedGatewayEntryConfig::new(
        "127.0.0.1:0",
        policy,
        vec![EgressBinding::http_proxy("eg-a", "http://127.0.0.1:18081")],
    );
    let mut connectors = HashMap::new();
    connectors.insert("eg-a".to_string(), FakeEgress::ok("eg-a"));
    let res = GatewayEntry::new(cfg, connectors);
    match res {
        Err(err) => {
            let msg = err.to_string();
            assert!(
                msg.contains("eg-missing") || msg.contains("not found"),
                "unexpected: {msg}"
            );
        }
        Ok(_) => panic!("expected config error"),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn invalid_domain_http_request_is_rejected_fail_closed() {
    let target_a = MockHttpTarget::start("from-a");
    let policy = DomainEgressPolicy {
        rules: vec![DomainEgressRule {
            id: "r-a".to_string(),
            pattern: "a.example".to_string(),
            egress_binding_id: "eg-a".to_string(),
        }],
        default_egress_binding_id: Some("eg-a".to_string()),
    };
    let cfg = RoutedGatewayEntryConfig::new(
        "127.0.0.1:0",
        policy,
        vec![EgressBinding::http_proxy("eg-a", "http://127.0.0.1:18081")],
    );
    let mut connectors = HashMap::new();
    connectors.insert(
        "eg-a".to_string(),
        FakeEgress::ok_to("eg-a", target_a.addr()),
    );
    let mut entry = GatewayEntry::new(cfg, connectors).unwrap();
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();

    // "localhost" 是单标签域名，策略解析会判定为非法 Domain
    let req = "GET http://localhost/test HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n";
    let mut s = TcpStream::connect(&addr).unwrap();
    s.write_all(req.as_bytes()).unwrap();
    s.shutdown(std::net::Shutdown::Write).ok();
    let mut out = String::new();
    s.read_to_string(&mut out).unwrap();
    assert!(
        out.contains("400") || out.contains("403"),
        "expected rejection, got: {out}"
    );
    assert!(!out.contains("from-a"));

    entry.stop().await.unwrap();
}
