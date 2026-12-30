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

fn header_names(req: &str) -> Vec<String> {
    req.lines()
        .skip(1)
        .take_while(|l| !l.is_empty())
        .filter_map(|l| l.split(':').next().map(|n| n.trim().to_ascii_lowercase()))
        .collect()
}

fn header_value<'a>(req: &'a str, name: &str) -> Option<&'a str> {
    let needle = name.to_ascii_lowercase();
    req.lines()
        .skip(1)
        .take_while(|l| !l.is_empty())
        .find_map(|l| {
            let mut parts = l.splitn(2, ':');
            let k = parts.next()?.trim().to_ascii_lowercase();
            let v = parts.next()?.trim();
            if k == needle { Some(v) } else { None }
        })
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn http_forward_strips_leak_and_proxy_headers() {
    let target = MockHttpTarget::start("ok");
    let upstream = target.addr();
    let (config, connectors) = single_egress_entry(&upstream);
    let mut entry = GatewayEntry::new(config, connectors).unwrap();
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();

    let req = format!(
        "GET http://{}/secret HTTP/1.1\r\nHost: {}\r\nX-Forwarded-For: 1.2.3.4\r\nX-Real-IP: 1.2.3.4\r\nForwarded: for=1.2.3.4\r\nVia: 1.1 proxy\r\nClient-IP: 1.2.3.4\r\nTrue-Client-IP: 1.2.3.4\r\nProxy-Authorization: Basic abc\r\nX-Forwarded-Host: evil\r\nX-Forwarded-Proto: https\r\nX-Forwarded-Port: 443\r\nConnection: close\r\n\r\n",
        upstream, upstream
    );
    let mut s = TcpStream::connect(&addr).unwrap();
    s.write_all(req.as_bytes()).unwrap();
    s.shutdown(std::net::Shutdown::Write).ok();
    let mut out = String::new();
    s.read_to_string(&mut out).unwrap();
    assert!(out.contains("200 OK"));

    let captured = target.last_request().to_ascii_lowercase();
    for forbidden in [
        "x-forwarded-for:",
        "x-real-ip:",
        "forwarded:",
        "via:",
        "client-ip:",
        "true-client-ip:",
        "proxy-authorization:",
        "proxy-connection:",
        "x-forwarded-host:",
        "x-forwarded-proto:",
        "x-forwarded-port:",
    ] {
        assert!(
            !captured.contains(forbidden),
            "leak header should be stripped: {forbidden}\nrequest:\n{captured}"
        );
    }

    entry.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn http_forward_strips_case_insensitive_and_duplicate_headers() {
    let target = MockHttpTarget::start("ok");
    let upstream = target.addr();
    let (config, connectors) = single_egress_entry(&upstream);
    let mut entry = GatewayEntry::new(config, connectors).unwrap();
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();

    let req = format!(
        "GET http://{}/dup HTTP/1.1\r\nHost: {}\r\nx-forwarded-for: 1.1.1.1\r\nX-FORWARDED-FOR: 2.2.2.2\r\nproxy-Connection: keep-alive\r\nConnection: close\r\n\r\n",
        upstream, upstream
    );
    let mut s = TcpStream::connect(&addr).unwrap();
    s.write_all(req.as_bytes()).unwrap();
    s.shutdown(std::net::Shutdown::Write).ok();
    let mut out = String::new();
    s.read_to_string(&mut out).unwrap();
    assert!(out.contains("200 OK"));

    let captured = target.last_request();
    let names = header_names(&captured);
    assert!(
        !names.iter().any(|n| n == "x-forwarded-for"),
        "all x-forwarded-for must be stripped: {captured}"
    );
    assert!(
        !names.iter().any(|n| n == "proxy-connection"),
        "proxy-connection must be stripped: {captured}"
    );

    entry.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn http_forward_preserves_business_headers_and_body() {
    let target = MockHttpTarget::start("ok");
    let upstream = target.addr();
    let (config, connectors) = single_egress_entry(&upstream);
    let mut entry = GatewayEntry::new(config, connectors).unwrap();
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();

    let body = "name=alice&age=30";
    let req = format!(
        "POST http://{}/submit HTTP/1.1\r\nHost: {}\r\nContent-Type: application/x-www-form-urlencoded\r\nX-Custom: keep-me\r\nAccept: */*\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        upstream,
        upstream,
        body.len(),
        body
    );
    let mut s = TcpStream::connect(&addr).unwrap();
    s.write_all(req.as_bytes()).unwrap();
    s.shutdown(std::net::Shutdown::Write).ok();
    let mut out = String::new();
    s.read_to_string(&mut out).unwrap();
    assert!(out.contains("200 OK"));

    let captured = target.last_request();
    let lower = captured.to_ascii_lowercase();
    assert!(
        lower.contains("x-custom: keep-me"),
        "business header must be preserved: {captured}"
    );
    assert!(
        lower.contains("content-type: application/x-www-form-urlencoded"),
        "content-type must be preserved: {captured}"
    );
    assert!(
        lower.contains("accept: */*"),
        "accept must be preserved: {captured}"
    );
    assert!(
        captured.ends_with(body) || captured.contains(body),
        "body must be preserved: {captured}"
    );
    assert!(
        header_value(&captured, "host").is_some(),
        "host must exist: {captured}"
    );
    // ensure method/path preserved
    assert!(
        captured.starts_with("POST /submit HTTP/1.1"),
        "method/path/version must be preserved: {captured}"
    );

    entry.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn connect_tunnel_does_not_inject_identity_headers() {
    let target = MockHttpTarget::start("pong");
    let upstream = target.addr();
    let (config, connectors) = single_egress_entry(&upstream);
    let mut entry = GatewayEntry::new(config, connectors).unwrap();
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();

    let mut s = TcpStream::connect(&addr).unwrap();
    let connect_req = format!(
        "CONNECT {} HTTP/1.1\r\nHost: {}\r\n\r\n",
        upstream, upstream
    );
    s.write_all(connect_req.as_bytes()).unwrap();
    let mut resp = [0u8; 1024];
    let n = s.read(&mut resp).unwrap();
    let resp_text = String::from_utf8_lossy(&resp[..n]).to_string();
    let lower = resp_text.to_ascii_lowercase();
    assert!(resp_text.contains("200"));
    for forbidden in [
        "x-forwarded-for",
        "x-real-ip",
        "forwarded:",
        "via:",
        "client-ip",
        "true-client-ip",
    ] {
        assert!(
            !lower.contains(forbidden),
            "connect response must not inject identity header {forbidden}: {resp_text}"
        );
    }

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
async fn http_forward_adds_host_when_missing() {
    let target = MockHttpTarget::start("ok");
    let upstream = target.addr();
    let (config, connectors) = single_egress_entry(&upstream);
    let mut entry = GatewayEntry::new(config, connectors).unwrap();
    entry.start().await.unwrap();
    let addr = entry.status().listen_addr.clone();

    let req = format!(
        "GET http://{}/nohost HTTP/1.1\r\nConnection: close\r\n\r\n",
        upstream
    );
    let mut s = TcpStream::connect(&addr).unwrap();
    s.write_all(req.as_bytes()).unwrap();
    s.shutdown(std::net::Shutdown::Write).ok();
    let mut out = String::new();
    s.read_to_string(&mut out).unwrap();
    assert!(out.contains("200 OK"));

    let captured = target.last_request();
    let host = header_value(&captured, "host").unwrap_or("");
    assert_eq!(
        host, upstream,
        "missing Host must be filled with target: {captured}"
    );

    entry.stop().await.unwrap();
}
