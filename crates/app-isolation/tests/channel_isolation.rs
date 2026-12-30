use app_isolation::{AppIsolationConfig, AppIsolationManager, ApplicationIsolationChannelConfig};
use domain_egress_policy::{DomainEgressPolicy, DomainEgressRule};
use gateway_entry::{BoxedTunnel, EgressConnector, ForwardingError, TargetAddr};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use tokio::net::TcpStream as TokioTcpStream;

#[derive(Clone)]
struct FakeEgress {
    id: String,
    fail: bool,
    fixed_target: Option<String>,
    calls: Arc<Mutex<Vec<String>>>,
}

impl FakeEgress {
    fn ok(id: &str, fixed_target: String) -> Self {
        Self {
            id: id.to_string(),
            fail: false,
            fixed_target: Some(fixed_target),
            calls: Arc::new(Mutex::new(Vec::new())),
        }
    }
    fn failing(id: &str) -> Self {
        Self {
            id: id.to_string(),
            fail: true,
            fixed_target: None,
            calls: Arc::new(Mutex::new(Vec::new())),
        }
    }
}

impl EgressConnector for FakeEgress {
    fn connect(
        &self,
        target: &TargetAddr,
    ) -> impl std::future::Future<Output = Result<BoxedTunnel, ForwardingError>> + Send {
        let id = self.id.clone();
        let fail = self.fail;
        let calls = self.calls.clone();
        let target_s = target.to_string();
        let dial = self
            .fixed_target
            .clone()
            .unwrap_or_else(|| target_s.clone());
        async move {
            calls.lock().unwrap().push(target_s.clone());
            if fail {
                return Err(ForwardingError::Egress {
                    egress_id: id,
                    reason: "egress unavailable".to_string(),
                });
            }
            let std_stream =
                std::net::TcpStream::connect(&dial).map_err(|e| ForwardingError::Target {
                    target: dial.clone(),
                    reason: format!("connect failed: {e}"),
                })?;
            std_stream
                .set_nonblocking(true)
                .map_err(|e| ForwardingError::Target {
                    target: dial.clone(),
                    reason: e.to_string(),
                })?;
            let stream =
                TokioTcpStream::from_std(std_stream).map_err(|e| ForwardingError::Target {
                    target: dial.clone(),
                    reason: e.to_string(),
                })?;
            Ok(Box::new(stream) as BoxedTunnel)
        }
    }
}

struct MockHttpTarget {
    port: u16,
    _handle: thread::JoinHandle<()>,
}

impl MockHttpTarget {
    fn start(body: &'static str) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { break };
                let body = body;
                thread::spawn(move || {
                    let mut buf = [0u8; 8192];
                    let _ = stream.read(&mut buf);
                    let resp = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        body.len(),
                        body
                    );
                    let _ = stream.write_all(resp.as_bytes());
                });
            }
        });
        Self {
            port: addr.port(),
            _handle: handle,
        }
    }
    fn addr(&self) -> String {
        format!("127.0.0.1:{}", self.port)
    }
}

fn channel(id: &str, listen: &str, egress_id: &str) -> ApplicationIsolationChannelConfig {
    ApplicationIsolationChannelConfig {
        channel_id: id.to_string(),
        listen_addr: listen.to_string(),
        policy: DomainEgressPolicy {
            rules: vec![DomainEgressRule {
                id: format!("r-{id}"),
                pattern: "example.com".to_string(),
                egress_binding_id: egress_id.to_string(),
            }],
            default_egress_binding_id: None,
        },
        egresses: vec![gateway_entry::EgressBinding::http_proxy(
            egress_id,
            "http://127.0.0.1:8080",
        )],
        max_connections: 64,
        enabled: true,
    }
}

fn send_proxy_http(proxy_addr: &str, target_host: &str) -> String {
    let mut s = TcpStream::connect(proxy_addr).unwrap();
    let req = format!(
        "GET http://{}/test HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n",
        target_host, target_host
    );
    s.write_all(req.as_bytes()).unwrap();
    s.shutdown(std::net::Shutdown::Write).ok();
    let mut out = String::new();
    let _ = s.read_to_string(&mut out);
    out
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn two_channels_route_only_to_their_own_egress() {
    let target_a = MockHttpTarget::start("from-a");
    let target_b = MockHttpTarget::start("from-b");
    let cfg = AppIsolationConfig {
        channels: vec![
            channel("app-a", "127.0.0.1:0", "eg-a"),
            channel("app-b", "127.0.0.1:0", "eg-b"),
        ],
    };
    let mut connectors: HashMap<String, HashMap<String, FakeEgress>> = HashMap::new();
    connectors.insert(
        "app-a".into(),
        HashMap::from([("eg-a".into(), FakeEgress::ok("eg-a", target_a.addr()))]),
    );
    connectors.insert(
        "app-b".into(),
        HashMap::from([("eg-b".into(), FakeEgress::ok("eg-b", target_b.addr()))]),
    );

    let mut mgr = AppIsolationManager::start(cfg, connectors).await.unwrap();
    let addr_a = mgr.listen_addr("app-a").unwrap();
    let addr_b = mgr.listen_addr("app-b").unwrap();

    let out_a = send_proxy_http(&addr_a, "example.com");
    let out_b = send_proxy_http(&addr_b, "example.com");
    assert!(out_a.contains("from-a"), "app-a must use eg-a: {out_a}");
    assert!(!out_a.contains("from-b"));
    assert!(out_b.contains("from-b"), "app-b must use eg-b: {out_b}");
    assert!(!out_b.contains("from-a"));

    mgr.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn concurrent_cross_channel_requests_do_not_mix() {
    let target_a = MockHttpTarget::start("from-a");
    let target_b = MockHttpTarget::start("from-b");
    let cfg = AppIsolationConfig {
        channels: vec![
            channel("app-a", "127.0.0.1:0", "eg-a"),
            channel("app-b", "127.0.0.1:0", "eg-b"),
        ],
    };
    let mut connectors: HashMap<String, HashMap<String, FakeEgress>> = HashMap::new();
    connectors.insert(
        "app-a".into(),
        HashMap::from([("eg-a".into(), FakeEgress::ok("eg-a", target_a.addr()))]),
    );
    connectors.insert(
        "app-b".into(),
        HashMap::from([("eg-b".into(), FakeEgress::ok("eg-b", target_b.addr()))]),
    );

    let mut mgr = AppIsolationManager::start(cfg, connectors).await.unwrap();
    let addr_a = mgr.listen_addr("app-a").unwrap();
    let addr_b = mgr.listen_addr("app-b").unwrap();

    let mut handles = vec![];
    for i in 0..10 {
        let (addr, expected, wrong) = if i % 2 == 0 {
            (addr_a.clone(), "from-a", "from-b")
        } else {
            (addr_b.clone(), "from-b", "from-a")
        };
        handles.push(thread::spawn(move || {
            let out = send_proxy_http(&addr, "example.com");
            (out, expected, wrong)
        }));
    }
    for h in handles {
        let (out, expected, wrong) = h.join().unwrap();
        assert!(out.contains(expected), "expected {expected}: {out}");
        assert!(!out.contains(wrong), "must not cross channels: {out}");
    }

    mgr.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn failed_channel_is_fail_closed_and_does_not_affect_other_channel() {
    let target_b = MockHttpTarget::start("from-b");
    let cfg = AppIsolationConfig {
        channels: vec![
            channel("app-a", "127.0.0.1:0", "eg-a"),
            channel("app-b", "127.0.0.1:0", "eg-b"),
        ],
    };
    let mut connectors: HashMap<String, HashMap<String, FakeEgress>> = HashMap::new();
    connectors.insert(
        "app-a".into(),
        HashMap::from([("eg-a".into(), FakeEgress::failing("eg-a"))]),
    );
    connectors.insert(
        "app-b".into(),
        HashMap::from([("eg-b".into(), FakeEgress::ok("eg-b", target_b.addr()))]),
    );

    let mut mgr = AppIsolationManager::start(cfg, connectors).await.unwrap();
    let addr_a = mgr.listen_addr("app-a").unwrap();
    let addr_b = mgr.listen_addr("app-b").unwrap();

    let out_a = send_proxy_http(&addr_a, "example.com");
    let out_b = send_proxy_http(&addr_b, "example.com");
    assert!(
        out_a.contains("502") || out_a.to_lowercase().contains("bad gateway"),
        "app-a must fail closed: {out_a}"
    );
    assert!(
        !out_a.contains("from-b"),
        "must not cross to app-b: {out_a}"
    );
    assert!(
        out_b.contains("from-b"),
        "app-b must remain isolated and working: {out_b}"
    );

    mgr.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn disabled_channel_is_rejected_on_start() {
    let mut ch = channel("app-a", "127.0.0.1:0", "eg-a");
    ch.enabled = false;
    let cfg = AppIsolationConfig { channels: vec![ch] };
    let mut connectors: HashMap<String, HashMap<String, FakeEgress>> = HashMap::new();
    connectors.insert(
        "app-a".into(),
        HashMap::from([("eg-a".into(), FakeEgress::failing("eg-a"))]),
    );

    let err = match AppIsolationManager::start(cfg, connectors).await {
        Ok(_) => panic!("disabled channel must be rejected"),
        Err(e) => e.to_string(),
    };
    assert!(err.contains("app-a"));
    assert!(err.contains("disabled"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn missing_connector_map_is_rejected_on_start() {
    let cfg = AppIsolationConfig {
        channels: vec![channel("app-a", "127.0.0.1:0", "eg-a")],
    };
    let connectors: HashMap<String, HashMap<String, FakeEgress>> = HashMap::new();
    let err = match AppIsolationManager::start(cfg, connectors).await {
        Ok(_) => panic!("missing connectors must be rejected"),
        Err(e) => e.to_string(),
    };
    assert!(err.contains("app-a"));
    assert!(err.contains("missing connectors"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn partial_start_failure_stops_already_started_channels() {
    // reserve a free port, then release it for channel-a
    let probe = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let reserved_port = probe.local_addr().unwrap().port();
    drop(probe);
    let listen_a = format!("127.0.0.1:{reserved_port}");

    let target_a = MockHttpTarget::start("from-a");
    let mut ch_b = channel("app-b", "127.0.0.1:0", "eg-b");
    ch_b.enabled = false; // forces start failure after app-a already started

    let cfg = AppIsolationConfig {
        channels: vec![channel("app-a", &listen_a, "eg-a"), ch_b],
    };
    let mut connectors: HashMap<String, HashMap<String, FakeEgress>> = HashMap::new();
    connectors.insert(
        "app-a".into(),
        HashMap::from([("eg-a".into(), FakeEgress::ok("eg-a", target_a.addr()))]),
    );
    connectors.insert(
        "app-b".into(),
        HashMap::from([("eg-b".into(), FakeEgress::ok("eg-b", "127.0.0.1:9".into()))]),
    );

    let err = match AppIsolationManager::start(cfg, connectors).await {
        Ok(_) => panic!("start must fail due to disabled app-b"),
        Err(e) => e.to_string(),
    };
    assert!(err.contains("app-b"));

    // app-a must not be left running
    std::thread::sleep(std::time::Duration::from_millis(50));
    let conn = std::net::TcpStream::connect(&listen_a);
    assert!(
        conn.is_err(),
        "already-started channel must be stopped on partial start failure"
    );
}
