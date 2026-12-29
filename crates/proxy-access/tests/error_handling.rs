mod common;

use proxy_access::{AccessError, AccessRequest, ProxyAccess, ReqwestProxyClient};
use std::time::Duration;

#[test]
fn proxy_unreachable_returns_proxy_failure() {
    // 127.0.0.1:1 基本不可连，触发 preflight 失败
    let client = ReqwestProxyClient::new();
    let req = AccessRequest::new("http://127.0.0.1:1", "https://example.com/");
    let err = client.fetch(&req).unwrap_err();
    match err {
        AccessError::ProxyFailure { proxy, reason } => {
            assert!(proxy.contains("127.0.0.1:1"));
            assert!(!reason.is_empty());
        }
        other => panic!("expected ProxyFailure, got {other:?}"),
    }
}

#[test]
fn target_failure_returns_target_failure() {
    let proxy = common::MockProxy::start();
    let client = ReqwestProxyClient::new().danger_accept_invalid_certs(true);
    // 目标端口未监听，代理可连通但目标不可达
    let req = AccessRequest::new(&proxy.url, "https://127.0.0.1:9/");
    let err = client.fetch(&req).unwrap_err();
    match err {
        AccessError::TargetFailure { target, .. } => {
            assert!(target.contains("127.0.0.1:9"));
        }
        other => panic!("expected TargetFailure, got {other:?}"),
    }
}

#[test]
fn response_too_large_returns_error() {
    let target = common::MockHttpsTarget::start("0123456789ABCDEF");
    let proxy = common::MockProxy::start();
    let client = ReqwestProxyClient::new().add_root_cert_pem(target.cert_pem.clone());
    let mut req = AccessRequest::new(&proxy.url, &target.url);
    req.max_response_bytes = 8;
    let err = client.fetch(&req).unwrap_err();
    match err {
        AccessError::ResponseTooLarge { limit_bytes } => assert_eq!(limit_bytes, 8),
        other => panic!("expected ResponseTooLarge, got {other:?}"),
    }
}

#[test]
fn invalid_proxy_is_rejected_before_network() {
    let client = ReqwestProxyClient::new();
    let req = AccessRequest::new("not-a-proxy", "https://example.com/");
    let err = client.fetch(&req).unwrap_err();
    assert!(matches!(err, AccessError::InvalidInput { field, .. } if field == "proxy"));
}

#[test]
fn invalid_target_is_rejected_before_network() {
    let client = ReqwestProxyClient::new();
    let req = AccessRequest::new("http://127.0.0.1:8081", "http://example.com/");
    let err = client.fetch(&req).unwrap_err();
    assert!(matches!(err, AccessError::InvalidInput { field, .. } if field == "target"));
}

#[test]
fn missing_input_is_rejected() {
    let client = ReqwestProxyClient::new();
    let req = AccessRequest::new("", "https://example.com/");
    let err = client.fetch(&req).unwrap_err();
    assert!(matches!(err, AccessError::InvalidInput { field, .. } if field == "proxy"));

    let req2 = AccessRequest::new("http://127.0.0.1:8081", "");
    let err2 = client.fetch(&req2).unwrap_err();
    assert!(matches!(err2, AccessError::InvalidInput { field, .. } if field == "target"));
}

#[test]
fn proxy_with_embedded_credentials_is_rejected() {
    let client = ReqwestProxyClient::new();
    let req = AccessRequest::new("http://user:pass@127.0.0.1:8081", "https://example.com/");
    let err = client.fetch(&req).unwrap_err();
    assert!(matches!(err, AccessError::InvalidInput { field, .. } if field == "proxy"));
}

#[test]
fn errors_do_not_leak_unrelated_sensitive_metadata() {
    let client = ReqwestProxyClient::new();
    let req = AccessRequest::new("http://user:pass@127.0.0.1:8081", "https://example.com/");
    let err = client.fetch(&req).unwrap_err();
    let msg = err.to_string();
    // 不应回显凭据；只应给出归因
    assert!(!msg.contains("user:pass"));
    assert!(!msg.contains("PASSWORD"));
    assert!(msg.contains("proxy"));
}
