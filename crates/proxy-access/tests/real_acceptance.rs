use proxy_access::{AccessRequest, ProxyAccess, ReqwestProxyClient};

/// 手工验收（需要本地代理可用）。
/// 运行方式见 specs/001-http-proxy-access/quickstart.md：
/// cargo test -p proxy-access --test real_acceptance -- --ignored --nocapture
#[test]
#[ignore = "requires local proxy at http://127.0.0.1:8081"]
fn real_proxy_access_to_chatgpt_share() {
    let client = ReqwestProxyClient::new();
    let req = AccessRequest::new(
        "http://127.0.0.1:8081",
        "https://chatgpt.com/share/6b320232-80b0-83e9-a299-538d4e6f11c6",
    );
    let result = client.fetch(&req).expect("real acceptance should succeed");
    assert_eq!(result.status_code, 200);
    assert!(!result.body.is_empty());
}
