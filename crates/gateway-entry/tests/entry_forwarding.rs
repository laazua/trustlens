mod common;

use common::{FakeEgress, MockHttpTarget};
use gateway_entry::{EgressBinding, GatewayEntry, RoutedGatewayEntryConfig};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpStream;

fn single_egress_entry(upstream: &str) -> (RoutedGatewayEntryConfig, HashMap<String, FakeEgress>) {
    let egress = EgressBinding::http_proxy("egress-1", format!("http://{upstream}"));
    let cfg = RoutedGatewayEntryConfig::single_egress("127.0.0.1:0", egress);
    let mut connectors = HashMap::new();
    connectors.insert("egress-1".to_string(), FakeEgress::ok("egress-1"));
    (cfg, connectors)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn connect_tunnel_forwards_bytes() {
    let target = MockHttpTarget::start("pong");
    let upstream = target.addr();
    let (config, connectors) = single_egress_entry(&upstream);
    let mut entry = GatewayEntry::new(config, connectors).unwrap();
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();

    // 通过 CONNECT 建隧道，然后发 HTTP 请求
    let mut s = TcpStream::connect(&addr).unwrap();
    let connect_req = format!(
        "CONNECT {} HTTP/1.1\r\nHost: {}\r\n\r\n",
        upstream, upstream
    );
    s.write_all(connect_req.as_bytes()).unwrap();
    let mut resp = [0u8; 1024];
    let n = s.read(&mut resp).unwrap();
    let resp_text = String::from_utf8_lossy(&resp[..n]);
    assert!(resp_text.contains("200"));

    let http_req = format!(
        "GET /ping HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n",
        upstream
    );
    s.write_all(http_req.as_bytes()).unwrap();
    let mut out = String::new();
    s.read_to_string(&mut out).unwrap();
    assert!(out.contains("200 OK"));
    assert!(out.contains("pong"));

    entry.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn http_proxy_request_is_forwarded_through_egress() {
    let target = MockHttpTarget::start("hello");
    let upstream = target.addr();
    let (config, connectors) = single_egress_entry(&upstream);
    let mut entry = GatewayEntry::new(config, connectors).unwrap();
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();

    let req = format!(
        "GET http://{}/hello HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n",
        upstream, upstream
    );
    let mut s = TcpStream::connect(&addr).unwrap();
    s.write_all(req.as_bytes()).unwrap();
    s.shutdown(std::net::Shutdown::Write).ok();
    let mut out = String::new();
    s.read_to_string(&mut out).unwrap();
    assert!(out.contains("200 OK"));
    assert!(out.contains("hello"));

    entry.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn forwarding_failure_returns_error_and_keeps_entry_running() {
    let (config, mut connectors) = single_egress_entry("127.0.0.1:1");
    connectors.insert("egress-1".to_string(), FakeEgress::ok("egress-1"));
    let mut entry = GatewayEntry::new(config, connectors).unwrap();
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();

    let req =
        "GET http://127.0.0.1:9/fail HTTP/1.1\r\nHost: 127.0.0.1:9\r\nConnection: close\r\n\r\n";
    let mut s = TcpStream::connect(&addr).unwrap();
    s.write_all(req.as_bytes()).unwrap();
    s.shutdown(std::net::Shutdown::Write).ok();
    let mut out = String::new();
    s.read_to_string(&mut out).unwrap();
    assert!(out.contains("502") || out.contains("Bad Gateway"));

    // 入口仍在运行
    assert!(matches!(
        entry.status().state,
        gateway_entry::EntryState::Running
    ));
    entry.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn concurrent_requests_are_isolated() {
    let target = MockHttpTarget::start("ok");
    let upstream = target.addr();
    let (config, connectors) = single_egress_entry(&upstream);
    let mut entry = GatewayEntry::new(config, connectors).unwrap();
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();

    let mut handles = vec![];
    for _ in 0..5 {
        let addr = addr.clone();
        let upstream = upstream.clone();
        handles.push(std::thread::spawn(move || {
            let req = format!(
                "GET http://{}/ok HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n",
                upstream, upstream
            );
            let mut s = TcpStream::connect(&addr).unwrap();
            s.write_all(req.as_bytes()).unwrap();
            s.shutdown(std::net::Shutdown::Write).ok();
            let mut out = String::new();
            s.read_to_string(&mut out).unwrap();
            out
        }));
    }
    for h in handles {
        let out = h.join().unwrap();
        assert!(out.contains("200 OK"));
    }
    entry.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn oversized_request_header_is_rejected() {
    let target = MockHttpTarget::start("ok");
    let upstream = target.addr();
    let (config, connectors) = single_egress_entry(&upstream);
    let mut entry = GatewayEntry::new(config, connectors).unwrap();
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();

    let huge = "a".repeat(70 * 1024);
    let req = format!(
        "GET http://{}/ok HTTP/1.1\r\nHost: {}\r\nX-Big: {}\r\n\r\n",
        upstream, upstream, huge
    );
    let mut s = TcpStream::connect(&addr).unwrap();
    s.write_all(req.as_bytes()).unwrap();
    s.shutdown(std::net::Shutdown::Write).ok();
    let mut out = String::new();
    let _ = s.read_to_string(&mut out);
    assert!(out.contains("400"));
    entry.stop().await.unwrap();
}
