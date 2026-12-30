mod common;

use proxy_access::{AccessRequest, ProxyAccess, ReqwestProxyClient};

#[test]
fn fetches_https_target_through_proxy() {
    let target = common::MockHttpsTarget::start("hello from target");
    let proxy = common::MockProxy::start();

    let client = ReqwestProxyClient::new().add_root_cert_pem(target.cert_pem.clone());
    let req = AccessRequest::new(&proxy.url, &target.url);
    let result = client.fetch(&req).expect("request should succeed");

    assert_eq!(result.status_code, 200);
    assert_eq!(String::from_utf8_lossy(&result.body), "hello from target");

    let hits = proxy.hits.lock().unwrap();
    assert!(!hits.is_empty(), "proxy should be hit");
    assert!(
        hits[0].starts_with("CONNECT localhost:"),
        "proxy should tunnel via CONNECT, got: {}",
        hits[0]
    );

    let paths = target.seen_paths.lock().unwrap();
    assert_eq!(paths.as_slice(), ["/hello?name=trustlens"]);
}
