mod common;

use common::{FakeEgress, MockHttpTarget};
use egress_binding as eb;
use gateway_entry::{
    EgressBinding, EntryError, EntryState, GatewayEntry, GatewayEntryConfig,
    RoutedGatewayEntryConfig,
};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

fn routed_single(
    listen: &str,
    egress_id: &str,
    endpoint: &str,
) -> (RoutedGatewayEntryConfig, HashMap<String, FakeEgress>) {
    let cfg = RoutedGatewayEntryConfig::single_egress(
        listen,
        EgressBinding::http_proxy(egress_id, endpoint),
    );
    let mut connectors = HashMap::new();
    connectors.insert(egress_id.to_string(), FakeEgress::ok(egress_id));
    (cfg, connectors)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn invalid_config_is_rejected_without_half_start() {
    let (mut cfg, connectors) = routed_single("127.0.0.1:0", "egress-1", "http://127.0.0.1:8081");
    cfg.listen_addr = "not-an-addr".to_string();
    let res = GatewayEntry::new(cfg, connectors);
    match res {
        Err(EntryError::InvalidConfig { field, .. }) => assert_eq!(field, "listen_addr"),
        Err(other) => panic!("unexpected error: {other:?}"),
        Ok(_) => panic!("expected invalid config"),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn listen_addr_in_use_fails_without_half_start() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let occupied = listener.local_addr().unwrap().to_string();
    let (cfg, connectors) = routed_single(&occupied, "egress-1", "http://127.0.0.1:8081");

    let mut entry = GatewayEntry::new(cfg, connectors).unwrap();
    let err = entry.start().await.unwrap_err();
    match err {
        EntryError::StartFailed { reason } => assert!(reason.contains("bind failed")),
        other => panic!("unexpected error: {other:?}"),
    }
    assert!(matches!(entry.status().state, EntryState::Failed));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn starts_with_valid_config_and_reports_status() {
    let (cfg, connectors) = routed_single("127.0.0.1:0", "egress-1", "http://127.0.0.1:8081");
    let mut entry = GatewayEntry::new(cfg, connectors).unwrap();
    entry.start().await.unwrap();
    let st = entry.status();
    assert!(matches!(st.state, EntryState::Running));
    assert!(st.listen_addr.starts_with("127.0.0.1:"));
    assert_eq!(st.egress_id, "egress-1");
    entry.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn accepts_enabled_binding_from_egress_binding_model() {
    let target = MockHttpTarget::start("ok");
    let binding = eb::EgressBinding {
        id: "eg-1".to_string(),
        kind: eb::EgressKind::HttpProxy,
        endpoint: "http://127.0.0.1:8081".to_string(),
        enabled: true,
    };
    // 兼容入口：先适配为入口绑定，再构造路由配置
    let eg = EgressBinding::try_from(binding).unwrap();
    let cfg = RoutedGatewayEntryConfig::single_egress("127.0.0.1:0", eg);
    let mut connectors = HashMap::new();
    connectors.insert("eg-1".to_string(), FakeEgress::ok("eg-1"));
    let mut entry = GatewayEntry::new(cfg, connectors).unwrap();
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();

    let req = format!(
        "GET {} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n",
        target.url("/ok"),
        target.addr()
    );
    let mut s = TcpStream::connect(&addr).unwrap();
    s.write_all(req.as_bytes()).unwrap();
    s.shutdown(std::net::Shutdown::Write).ok();
    let mut out = String::new();
    s.read_to_string(&mut out).unwrap();
    assert!(out.contains("200 OK"));
    assert!(out.contains("ok"));

    entry.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn disabled_binding_is_rejected_fail_closed() {
    let binding = eb::EgressBinding {
        id: "eg-disabled".to_string(),
        kind: eb::EgressKind::HttpProxy,
        endpoint: "http://127.0.0.1:8081".to_string(),
        enabled: false,
    };
    let cfg = GatewayEntryConfig::try_from_egress_binding("127.0.0.1:0", binding);
    match cfg {
        Err(err) => {
            let msg = err.to_string();
            assert!(msg.contains("egress") || msg.to_lowercase().contains("disabled"));
        }
        Ok(_) => panic!("disabled binding must be rejected"),
    }

    // 手工构造也必须被校验拒绝
    let mut bad = EgressBinding::http_proxy("eg-disabled", "http://127.0.0.1:8081");
    bad.enabled = false;
    let cfg = RoutedGatewayEntryConfig::single_egress("127.0.0.1:0", bad);
    let mut connectors = HashMap::new();
    connectors.insert("eg-disabled".to_string(), FakeEgress::ok("eg-disabled"));
    let res = GatewayEntry::new(cfg, connectors);
    match res {
        Err(err) => {
            let msg = err.to_string();
            assert!(msg.contains("egress") || msg.to_lowercase().contains("disabled"));
        }
        Ok(_) => panic!("disabled binding must be rejected on validate"),
    }
}

#[test]
fn invalid_binding_maps_field_to_egress_endpoint() {
    let binding = eb::EgressBinding {
        id: "eg-bad".to_string(),
        kind: eb::EgressKind::HttpProxy,
        endpoint: "http://127.0.0.1".to_string(), // missing port
        enabled: true,
    };
    let err = GatewayEntryConfig::try_from_egress_binding("127.0.0.1:0", binding).unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("egress.endpoint"), "unexpected error: {msg}");
}

#[test]
fn embedded_credentials_are_rejected_without_echoing_secret() {
    let binding = eb::EgressBinding {
        id: "eg-bad".to_string(),
        kind: eb::EgressKind::HttpProxy,
        endpoint: "http://user:pass@127.0.0.1:8081".to_string(),
        enabled: true,
    };
    let err = GatewayEntryConfig::try_from_egress_binding("127.0.0.1:0", binding).unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("egress.endpoint"));
    assert!(!msg.contains("user:pass"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn stop_marks_stopped_and_refuses_new_connections() {
    let (cfg, connectors) = routed_single("127.0.0.1:0", "egress-1", "http://127.0.0.1:8081");
    let mut entry = GatewayEntry::new(cfg, connectors).unwrap();
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();

    entry.stop().await.unwrap();
    assert!(matches!(entry.status().state, EntryState::Stopped));

    std::thread::sleep(Duration::from_millis(30));
    let conn = TcpStream::connect(&addr);
    assert!(conn.is_err());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn max_connections_limits_new_connections() {
    let target = MockHttpTarget::start("ok");
    let upstream = target.addr();
    let (mut cfg, connectors) =
        routed_single("127.0.0.1:0", "egress-1", &format!("http://{upstream}"));
    cfg.max_connections = 1;
    let mut entry = GatewayEntry::new(cfg, connectors).unwrap();
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();

    let mut hold = TcpStream::connect(&addr).unwrap();
    let partial = format!(
        "GET http://{}/hold HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n",
        upstream, upstream
    );
    hold.write_all(partial.as_bytes()).unwrap();

    std::thread::sleep(Duration::from_millis(50));

    let mut second = TcpStream::connect(&addr).unwrap();
    let req2 = format!(
        "GET http://{}/second HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n",
        upstream, upstream
    );
    second.write_all(req2.as_bytes()).unwrap();
    second.shutdown(std::net::Shutdown::Write).ok();
    let mut out = String::new();
    let _ = second.read_to_string(&mut out);
    assert!(out.contains("503") || out.is_empty());

    hold.write_all(b"\r\n").unwrap();
    let mut out1 = String::new();
    let _ = hold.read_to_string(&mut out1);
    assert!(out1.contains("200 OK"));

    entry.stop().await.unwrap();
}
