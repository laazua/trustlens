#[path = "common/mod.rs"]
mod common;

use encrypted_dns::{
    DnsExchangeRequest, DnsUpstreamKind, EncryptedDnsTransport, EncryptedDnsUpstreamConfig,
    RealEncryptedDnsTransport, TransportError,
};
use std::time::Duration;

fn cfg(addr: &str, server_name: &str) -> EncryptedDnsUpstreamConfig {
    EncryptedDnsUpstreamConfig {
        kind: DnsUpstreamKind::Dot,
        endpoint: addr.to_string(),
        server_name: server_name.to_string(),
        timeout_ms: 1000,
    }
}

fn dns_query() -> Vec<u8> {
    // minimal A query for example.com (id 0x1234)
    vec![
        0x12, 0x34, 0x01, 0x00, 0x00, 0x01, 0, 0, 0, 0, 0, 0, 7, b'e', b'x', b'a', b'm', b'p',
        b'l', b'e', 3, b'c', b'o', b'm', 0, 0, 1, 0, 1,
    ]
}
fn dns_response() -> Vec<u8> {
    let mut v = dns_query();
    v[2] = 0x81;
    v[3] = 0x80; // response
    v[7] = 1; // ancount
    v.extend_from_slice(&[0xC0, 0x0C, 0, 1, 0, 1, 0, 0, 0, 60, 0, 4, 1, 2, 3, 4]);
    v
}

#[test]
fn dot_real_transport_success() {
    let server = common::start_dot_server("dns.test", dns_response());
    let transport =
        RealEncryptedDnsTransport::with_roots(common::root_store(server.cert_der.clone()));
    let resp = transport
        .exchange(&DnsExchangeRequest {
            upstream: cfg(&server.addr, &server.server_name),
            dns_message: dns_query(),
        })
        .unwrap();
    assert_eq!(resp.dns_message, dns_response());
    server.stop();
}

#[test]
fn dot_real_transport_identity_mismatch_fails_closed() {
    let server = common::start_dot_server("dns.test", dns_response());
    let transport =
        RealEncryptedDnsTransport::with_roots(common::root_store(server.cert_der.clone()));
    let err = transport
        .exchange(&DnsExchangeRequest {
            upstream: cfg(&server.addr, "wrong.test"),
            dns_message: dns_query(),
        })
        .unwrap_err();
    assert!(matches!(
        err,
        TransportError::IdentityVerificationFailed
            | TransportError::TransportFailure
            | TransportError::Timeout
    ));
    server.stop();
}

#[test]
fn dot_real_transport_timeout_fails_closed() {
    // server that never responds
    let server = common::start_dot_server_with("dns.test", |_req| {
        std::thread::sleep(Duration::from_millis(1500));
        Some(dns_response())
    });
    let mut upstream = cfg(&server.addr, &server.server_name);
    upstream.timeout_ms = 100;
    let transport =
        RealEncryptedDnsTransport::with_roots(common::root_store(server.cert_der.clone()));
    let err = transport
        .exchange(&DnsExchangeRequest {
            upstream,
            dns_message: dns_query(),
        })
        .unwrap_err();
    assert!(matches!(
        err,
        TransportError::Timeout
            | TransportError::TransportFailure
            | TransportError::InvalidResponse
    ));
    server.stop();
}

#[test]
fn dot_real_transport_connection_failure_fails_closed() {
    // port not listening
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    drop(listener);
    let transport = RealEncryptedDnsTransport::new().unwrap();
    let err = transport
        .exchange(&DnsExchangeRequest {
            upstream: cfg(&addr.to_string(), "localhost"),
            dns_message: dns_query(),
        })
        .unwrap_err();
    assert!(matches!(
        err,
        TransportError::TransportFailure | TransportError::Timeout
    ));
}

#[test]
fn dot_real_transport_invalid_empty_response_fails_closed() {
    let server = common::start_dot_server_with("dns.test", |_req| Some(vec![])); // empty body
    let transport =
        RealEncryptedDnsTransport::with_roots(common::root_store(server.cert_der.clone()));
    let err = transport
        .exchange(&DnsExchangeRequest {
            upstream: cfg(&server.addr, &server.server_name),
            dns_message: dns_query(),
        })
        .unwrap_err();
    assert!(matches!(
        err,
        TransportError::InvalidResponse | TransportError::TransportFailure
    ));
    server.stop();
}
