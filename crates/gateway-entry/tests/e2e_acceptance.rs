mod common;

use common::{MockHttpTarget, send_http_proxy_get};
use gateway_entry::{EgressBinding, GatewayEntry, RoutedGatewayEntryConfig};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpStream;

fn cfg_for_target(
    target_host: &str,
    target_port: u16,
) -> (
    RoutedGatewayEntryConfig,
    HashMap<String, common::FakeEgress>,
) {
    let policy = domain_egress_policy::DomainEgressPolicy {
        rules: vec![],
        default_egress_binding_id: Some("egress-1".to_string()),
    };
    let cfg = RoutedGatewayEntryConfig::new(
        "127.0.0.1:0",
        policy,
        vec![EgressBinding::http_proxy("egress-1", "http://127.0.0.1:1")],
    );
    let egress = common::FakeEgress::ok_to("egress-1", format!("{}:{}", target_host, target_port));
    let mut connectors = HashMap::new();
    connectors.insert("egress-1".to_string(), egress);
    (cfg, connectors)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn http_proxy_end_to_end_success() {
    let target = MockHttpTarget::start("hello-e2e");
    let (cfg, connectors) = cfg_for_target(&target.host, target.port);
    let mut entry = GatewayEntry::new(cfg, connectors).unwrap();
    entry.start().await.unwrap();

    let out = send_http_proxy_get(&entry.status().listen_addr, "example.com", "/");
    assert!(out.contains("200 OK"));
    assert!(out.contains("hello-e2e"));

    entry.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn connect_end_to_end_success() {
    let target = MockHttpTarget::start("hello-connect");
    let (cfg, connectors) = cfg_for_target(&target.host, target.port);
    let mut entry = GatewayEntry::new(cfg, connectors).unwrap();
    entry.start().await.unwrap();

    let mut s = TcpStream::connect(entry.status().listen_addr.clone()).unwrap();
    let req = format!(
        "CONNECT {}:{} HTTP/1.1\r\nHost: {}:{}\r\n\r\n",
        target.host, target.port, target.host, target.port
    );
    s.write_all(req.as_bytes()).unwrap();
    let mut buf = [0u8; 4096];
    let n = s.read(&mut buf).unwrap();
    let head = String::from_utf8_lossy(&buf[..n]).to_string();
    assert!(head.contains("200 Connection Established"));

    let http_req = format!(
        "GET / HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n",
        target.host
    );
    s.write_all(http_req.as_bytes()).unwrap();
    let mut out = String::new();
    s.read_to_string(&mut out).unwrap();
    assert!(out.contains("200 OK"));
    assert!(out.contains("hello-connect"));

    entry.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn denied_target_fails_closed() {
    let target = MockHttpTarget::start("should-not-pass");
    let (mut cfg, connectors) = cfg_for_target(&target.host, target.port);
    cfg.allowlist = Some(domain_egress_policy::TargetAllowlist {
        rules: vec![domain_egress_policy::AllowlistRule {
            pattern: "allowed.example.com".to_string(),
        }],
    });
    let mut entry = GatewayEntry::new(cfg, connectors).unwrap();
    entry.start().await.unwrap();

    let out = send_http_proxy_get(&entry.status().listen_addr, "blocked.example", "/");
    assert!(out.contains("403"));
    assert!(!out.contains("should-not-pass"));

    entry.stop().await.unwrap();
}
