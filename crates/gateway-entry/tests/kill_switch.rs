mod common;

use common::{MockHttpTarget, send_http_proxy_get};
use gateway_entry::{
    BoxedTunnel, EgressBinding, EgressConnector, ForwardingError, GatewayEntry,
    RoutedGatewayEntryConfig, TargetAddr,
};
use std::collections::HashMap;
use std::io::Read;
use std::net::TcpListener;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tokio::net::TcpStream as TokioTcpStream;

struct FailingConnector;

impl EgressConnector for FailingConnector {
    fn connect(
        &self,
        _target: &TargetAddr,
    ) -> impl std::future::Future<Output = Result<BoxedTunnel, ForwardingError>> + Send {
        async move {
            Err(ForwardingError::Egress {
                egress_id: "egress-1".to_string(),
                reason: "tunnel unavailable".to_string(),
            })
        }
    }
}

#[derive(Clone)]
struct ToggleConnector {
    fail: Arc<AtomicBool>,
    upstream: String,
}

impl EgressConnector for ToggleConnector {
    fn connect(
        &self,
        _target: &TargetAddr,
    ) -> impl std::future::Future<Output = Result<BoxedTunnel, ForwardingError>> + Send {
        let fail = self.fail.load(Ordering::SeqCst);
        let upstream = self.upstream.clone();
        async move {
            if fail {
                return Err(ForwardingError::Egress {
                    egress_id: "egress-1".to_string(),
                    reason: "tunnel unavailable".to_string(),
                });
            }
            let std_stream =
                std::net::TcpStream::connect(&upstream).map_err(|e| ForwardingError::Target {
                    target: upstream.clone(),
                    reason: format!("connect failed: {e}"),
                })?;
            std_stream
                .set_nonblocking(true)
                .map_err(|e| ForwardingError::Target {
                    target: upstream.clone(),
                    reason: e.to_string(),
                })?;
            let stream =
                TokioTcpStream::from_std(std_stream).map_err(|e| ForwardingError::Target {
                    target: upstream.clone(),
                    reason: e.to_string(),
                })?;
            Ok(Box::new(stream) as BoxedTunnel)
        }
    }
}

fn routed_cfg() -> RoutedGatewayEntryConfig {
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

fn count_target_hits(listener: &TcpListener, duration: Duration) -> usize {
    listener.set_nonblocking(true).unwrap();
    let start = std::time::Instant::now();
    let mut hits = 0usize;
    while start.elapsed() < duration {
        match listener.accept() {
            Ok((mut s, _)) => {
                hits += 1;
                let mut buf = [0u8; 64];
                let _ = s.read(&mut buf);
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(_) => break,
        }
    }
    hits
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn tunnel_unavailable_is_blocked_with_no_direct_fallback() {
    let target_listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let target_host = format!("127.0.0.1:{}", target_listener.local_addr().unwrap().port());

    let mut connectors = HashMap::new();
    connectors.insert("egress-1".to_string(), FailingConnector);
    let mut entry = GatewayEntry::new(routed_cfg(), connectors).unwrap();
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();

    let out = send_http_proxy_get(&addr, &target_host, "/secret");
    assert!(
        out.contains("502") || out.to_lowercase().contains("bad gateway"),
        "must block: {out}"
    );
    assert!(!out.contains("SECRET-BODY"));

    let hits = count_target_hits(&target_listener, Duration::from_millis(200));
    assert_eq!(hits, 0, "direct fallback must not happen");

    entry.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn concurrent_tunnel_failures_are_all_blocked() {
    let target_listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let target_host = format!("127.0.0.1:{}", target_listener.local_addr().unwrap().port());

    let mut connectors = HashMap::new();
    connectors.insert("egress-1".to_string(), FailingConnector);
    let mut entry = GatewayEntry::new(routed_cfg(), connectors).unwrap();
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();

    let mut handles = vec![];
    for _ in 0..8 {
        let addr = addr.clone();
        let host = target_host.clone();
        handles.push(std::thread::spawn(move || {
            send_http_proxy_get(&addr, &host, "/")
        }));
    }
    for h in handles {
        let out = h.join().unwrap();
        assert!(
            out.contains("502") || out.to_lowercase().contains("bad gateway"),
            "must block: {out}"
        );
    }

    let hits = count_target_hits(&target_listener, Duration::from_millis(200));
    assert_eq!(hits, 0, "no direct fallback under concurrency");

    entry.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn default_policy_blocks_and_error_is_actionable_without_leaking_secrets() {
    let mut connectors = HashMap::new();
    connectors.insert("egress-1".to_string(), FailingConnector);
    let mut entry = GatewayEntry::new(routed_cfg(), connectors).unwrap(); // 默认安全
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();

    let out = send_http_proxy_get(&addr, "example.com", "/");
    assert!(out.contains("502"));
    assert!(out.to_lowercase().contains("bad gateway"));
    assert!(out.contains("tunnel unavailable") || out.contains("egress"));
    assert!(!out.to_lowercase().contains("password"));
    assert!(!out.to_lowercase().contains("authorization: basic"));

    entry.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn blocked_then_recovered_tunnel_allows_new_session() {
    let target = MockHttpTarget::start("ok-after-recovery");
    let fail = Arc::new(AtomicBool::new(true));
    let mut connectors = HashMap::new();
    connectors.insert(
        "egress-1".to_string(),
        ToggleConnector {
            fail: fail.clone(),
            upstream: target.addr(),
        },
    );
    let mut entry = GatewayEntry::new(routed_cfg(), connectors).unwrap();
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();

    let blocked = send_http_proxy_get(&addr, "example.com", "/blocked");
    assert!(blocked.contains("502"));

    fail.store(false, Ordering::SeqCst);
    let ok = send_http_proxy_get(&addr, "example.com", "/ok");
    assert!(ok.contains("200 OK"));
    assert!(ok.contains("ok-after-recovery"));

    entry.stop().await.unwrap();
}
