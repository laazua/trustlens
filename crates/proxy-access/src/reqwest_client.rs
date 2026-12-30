use crate::ProxyAccess;
use crate::model::{AccessError, AccessRequest, AccessResult};
use crate::validate::validate_request;
use std::io::Read;
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;
use url::Url;

#[derive(Debug, Clone, Default)]
pub struct ReqwestProxyClient {
    danger_accept_invalid_certs: bool,
    extra_root_cert_pem: Option<Vec<u8>>,
}

impl ReqwestProxyClient {
    pub fn new() -> Self {
        Self::default()
    }

    /// 仅用于测试自签名证书场景；生产使用保持默认安全校验。
    pub fn danger_accept_invalid_certs(mut self, yes: bool) -> Self {
        self.danger_accept_invalid_certs = yes;
        self
    }

    pub fn add_root_cert_pem(mut self, pem: Vec<u8>) -> Self {
        self.extra_root_cert_pem = Some(pem);
        self
    }
}

impl ProxyAccess for ReqwestProxyClient {
    fn fetch(&self, request: &AccessRequest) -> Result<AccessResult, AccessError> {
        validate_request(request)?;
        preflight_proxy(request)?;

        let proxy =
            reqwest::Proxy::all(&request.proxy.url).map_err(|e| AccessError::ProxyFailure {
                proxy: request.proxy.url.clone(),
                reason: format!("invalid proxy: {e}"),
            })?;

        let mut builder = reqwest::blocking::Client::builder()
            .proxy(proxy)
            .timeout(request.timeout)
            .redirect(reqwest::redirect::Policy::limited(10));
        if self.danger_accept_invalid_certs {
            builder = builder.danger_accept_invalid_certs(true);
        }
        if let Some(pem) = &self.extra_root_cert_pem {
            let cert =
                reqwest::Certificate::from_pem(pem).map_err(|e| AccessError::InvalidInput {
                    field: "root_cert".to_string(),
                    reason: format!("invalid certificate: {e}"),
                })?;
            builder = builder.add_root_certificate(cert);
        }
        let client = builder.build().map_err(|e| AccessError::ProxyFailure {
            proxy: request.proxy.url.clone(),
            reason: format!("client build failed: {e}"),
        })?;

        let resp = client
            .get(&request.target.url)
            .send()
            .map_err(|e| classify_reqwest_error(e, request))?;

        let status_code = resp.status().as_u16();
        let final_url = Some(resp.url().to_string());
        let body = read_body_limited(resp, request.max_response_bytes, &request.target.url)?;

        Ok(AccessResult {
            status_code,
            body,
            final_url,
        })
    }
}

fn preflight_proxy(request: &AccessRequest) -> Result<(), AccessError> {
    let url = Url::parse(&request.proxy.url).map_err(|e| AccessError::InvalidInput {
        field: "proxy".to_string(),
        reason: format!("invalid URL: {e}"),
    })?;
    let host = url.host_str().ok_or_else(|| AccessError::InvalidInput {
        field: "proxy".to_string(),
        reason: "host is required".to_string(),
    })?;
    let port = url.port().ok_or_else(|| AccessError::InvalidInput {
        field: "proxy".to_string(),
        reason: "explicit port is required".to_string(),
    })?;
    let addr = (host, port)
        .to_socket_addrs()
        .map_err(|e| AccessError::ProxyFailure {
            proxy: request.proxy.url.clone(),
            reason: format!("resolve failed: {e}"),
        })?
        .next()
        .ok_or_else(|| AccessError::ProxyFailure {
            proxy: request.proxy.url.clone(),
            reason: "resolve returned no address".to_string(),
        })?;

    let timeout = request.timeout.min(Duration::from_secs(5));
    TcpStream::connect_timeout(&addr, timeout).map_err(|e| AccessError::ProxyFailure {
        proxy: request.proxy.url.clone(),
        reason: format!("connect failed: {e}"),
    })?;
    Ok(())
}

fn read_body_limited(
    mut resp: reqwest::blocking::Response,
    limit: usize,
    target: &str,
) -> Result<Vec<u8>, AccessError> {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 8192];
    loop {
        let n = resp
            .read(&mut chunk)
            .map_err(|e| AccessError::TargetFailure {
                target: target.to_string(),
                reason: format!("read body failed: {e}"),
            })?;
        if n == 0 {
            break;
        }
        if buf.len() + n > limit {
            return Err(AccessError::ResponseTooLarge { limit_bytes: limit });
        }
        buf.extend_from_slice(&chunk[..n]);
    }
    Ok(buf)
}

fn classify_reqwest_error(err: reqwest::Error, request: &AccessRequest) -> AccessError {
    let msg = err.to_string();
    let lower = msg.to_lowercase();
    // preflight 已确认代理可连通；tunnel 失败表示代理无法到达目标
    if lower.contains("tunnel") {
        return AccessError::TargetFailure {
            target: request.target.url.clone(),
            reason: msg,
        };
    }
    if lower.contains("proxy") {
        return AccessError::ProxyFailure {
            proxy: request.proxy.url.clone(),
            reason: msg,
        };
    }
    AccessError::TargetFailure {
        target: request.target.url.clone(),
        reason: msg,
    }
}
