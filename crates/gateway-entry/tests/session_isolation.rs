mod common;

use common::{FakeEgress, MockHttpTarget, send_http_proxy_get};
use gateway_entry::{EgressBinding, GatewayEntry, RoutedGatewayEntryConfig};
use std::collections::HashMap;
use std::io::Write;
use std::net::TcpStream;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn concurrent_sessions_do_not_crosstalk() {
    let target_a = MockHttpTarget::start("from-a");
    let target_b = MockHttpTarget::start("from-b");
    // route by domain to different connectors/targets
    let policy = domain_egress_policy::DomainEgressPolicy {
        rules: vec![
            domain_egress_policy::DomainEgressRule {
                id: "r-a".into(),
                pattern: "a.example".into(),
                egress_binding_id: "eg-a".into(),
            },
            domain_egress_policy::DomainEgressRule {
                id: "r-b".into(),
                pattern: "b.example".into(),
                egress_binding_id: "eg-b".into(),
            },
        ],
        default_egress_binding_id: None,
    };
    let cfg = RoutedGatewayEntryConfig::new(
        "127.0.0.1:0",
        policy,
        vec![
            EgressBinding::http_proxy("eg-a", "http://127.0.0.1:1"),
            EgressBinding::http_proxy("eg-b", "http://127.0.0.1:2"),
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
    let mut entry = GatewayEntry::new(cfg, connectors).unwrap();
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();

    let mut handles = vec![];
    for i in 0..10 {
        let addr = addr.clone();
        let (host, expected, wrong) = if i % 2 == 0 {
            ("a.example", "from-a", "from-b")
        } else {
            ("b.example", "from-b", "from-a")
        };
        handles.push(std::thread::spawn(move || {
            let out = send_http_proxy_get(&addr, host, "/s");
            (out, expected, wrong)
        }));
    }
    for h in handles {
        let (out, expected, wrong) = h.join().unwrap();
        assert!(out.contains(expected), "expected {expected}: {out}");
        assert!(!out.contains(wrong), "cross-session leak: {out}");
    }

    entry.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sequential_sessions_do_not_reuse_previous_context() {
    let target_a = MockHttpTarget::start("from-a");
    let target_b = MockHttpTarget::start("from-b");
    let policy = domain_egress_policy::DomainEgressPolicy {
        rules: vec![
            domain_egress_policy::DomainEgressRule {
                id: "r-a".into(),
                pattern: "a.example".into(),
                egress_binding_id: "eg-a".into(),
            },
            domain_egress_policy::DomainEgressRule {
                id: "r-b".into(),
                pattern: "b.example".into(),
                egress_binding_id: "eg-b".into(),
            },
        ],
        default_egress_binding_id: None,
    };
    let cfg = RoutedGatewayEntryConfig::new(
        "127.0.0.1:0",
        policy,
        vec![
            EgressBinding::http_proxy("eg-a", "http://127.0.0.1:1"),
            EgressBinding::http_proxy("eg-b", "http://127.0.0.1:2"),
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
    let mut entry = GatewayEntry::new(cfg, connectors).unwrap();
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();

    let out1 = send_http_proxy_get(&addr, "a.example", "/one");
    assert!(out1.contains("from-a"));
    assert!(!out1.contains("from-b"));

    let out2 = send_http_proxy_get(&addr, "b.example", "/two");
    assert!(out2.contains("from-b"));
    assert!(!out2.contains("from-a"));

    entry.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn failing_session_does_not_pollute_other_sessions() {
    let target_b = MockHttpTarget::start("from-b");
    let policy = domain_egress_policy::DomainEgressPolicy {
        rules: vec![
            domain_egress_policy::DomainEgressRule {
                id: "r-a".into(),
                pattern: "a.example".into(),
                egress_binding_id: "eg-a".into(),
            },
            domain_egress_policy::DomainEgressRule {
                id: "r-b".into(),
                pattern: "b.example".into(),
                egress_binding_id: "eg-b".into(),
            },
        ],
        default_egress_binding_id: None,
    };
    let cfg = RoutedGatewayEntryConfig::new(
        "127.0.0.1:0",
        policy,
        vec![
            EgressBinding::http_proxy("eg-a", "http://127.0.0.1:1"),
            EgressBinding::http_proxy("eg-b", "http://127.0.0.1:2"),
        ],
    );
    let mut connectors = HashMap::new();
    connectors.insert("eg-a".to_string(), FakeEgress::failing("eg-a"));
    connectors.insert(
        "eg-b".to_string(),
        FakeEgress::ok_to("eg-b", target_b.addr()),
    );
    let mut entry = GatewayEntry::new(cfg, connectors).unwrap();
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();

    let out_fail = send_http_proxy_get(&addr, "a.example", "/fail");
    assert!(out_fail.contains("502") || out_fail.to_lowercase().contains("bad gateway"));
    assert!(!out_fail.contains("from-b"));

    let out_ok = send_http_proxy_get(&addr, "b.example", "/ok");
    assert!(out_ok.contains("from-b"));
    assert!(out_ok.contains("200 OK"));

    entry.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn session_close_allows_new_independent_session() {
    let target = MockHttpTarget::start("ok");
    let policy = domain_egress_policy::DomainEgressPolicy {
        rules: vec![],
        default_egress_binding_id: Some("egress-1".to_string()),
    };
    let cfg = RoutedGatewayEntryConfig::new(
        "127.0.0.1:0",
        policy,
        vec![EgressBinding::http_proxy("egress-1", "http://127.0.0.1:1")],
    );
    let mut connectors = HashMap::new();
    connectors.insert(
        "egress-1".to_string(),
        FakeEgress::ok_to("egress-1", target.addr()),
    );
    let mut entry = GatewayEntry::new(cfg, connectors).unwrap();
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();

    for i in 0..3 {
        let out = send_http_proxy_get(&addr, "example.com", &format!("/n{i}"));
        assert!(out.contains("200 OK"), "iteration {i}: {out}");
        assert!(out.contains("ok"));
    }

    entry.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn over_limit_session_is_rejected_fail_closed() {
    let target = MockHttpTarget::start("ok");
    let policy = domain_egress_policy::DomainEgressPolicy {
        rules: vec![],
        default_egress_binding_id: Some("egress-1".to_string()),
    };
    let mut cfg = RoutedGatewayEntryConfig::new(
        "127.0.0.1:0",
        policy,
        vec![EgressBinding::http_proxy("egress-1", "http://127.0.0.1:1")],
    );
    cfg.max_connections = 1;
    let mut connectors = HashMap::new();
    connectors.insert(
        "egress-1".to_string(),
        FakeEgress::ok_to("egress-1", target.addr()),
    );
    let mut entry = GatewayEntry::new(cfg, connectors).unwrap();
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();

    // hold one connection open
    let mut hold = TcpStream::connect(&addr).unwrap();
    let req = "GET http://example.com/hold HTTP/1.1\r\nHost: example.com\r\n\r\n";
    hold.write_all(req.as_bytes()).unwrap();
    // give server time to accept and occupy permit
    std::thread::sleep(std::time::Duration::from_millis(100));

    // second session should be rejected
    let out = send_http_proxy_get(&addr, "example.com", "/second");
    assert!(
        out.contains("503") || out.to_lowercase().contains("service unavailable"),
        "over-limit must be rejected: {out}"
    );

    drop(hold);
    entry.stop().await.unwrap();
}
