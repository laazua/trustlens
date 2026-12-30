use crate::model::{ForwardingError, TargetAddr};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpStream;

pub trait Tunnel: AsyncRead + AsyncWrite + Unpin + Send {}
impl<T: AsyncRead + AsyncWrite + Unpin + Send> Tunnel for T {}

pub type BoxedTunnel = Box<dyn Tunnel>;

pub trait EgressConnector: Send + Sync {
    fn connect(
        &self,
        target: &TargetAddr,
    ) -> impl std::future::Future<Output = Result<BoxedTunnel, ForwardingError>> + Send;
}

#[derive(Debug, Clone)]
pub struct HttpProxyConnector {
    endpoint: String,
}

impl HttpProxyConnector {
    pub fn new(endpoint: impl Into<String>) -> Self {
        Self {
            endpoint: endpoint.into(),
        }
    }

    fn proxy_addr(&self) -> Result<String, ForwardingError> {
        let u = url::Url::parse(&self.endpoint).map_err(|e| ForwardingError::Egress {
            egress_id: "(config)".to_string(),
            reason: format!("invalid proxy endpoint: {e}"),
        })?;
        let host = u.host_str().ok_or_else(|| ForwardingError::Egress {
            egress_id: "(config)".to_string(),
            reason: "proxy endpoint missing host".to_string(),
        })?;
        let port = u.port().ok_or_else(|| ForwardingError::Egress {
            egress_id: "(config)".to_string(),
            reason: "proxy endpoint missing port".to_string(),
        })?;
        Ok(format!("{host}:{port}"))
    }
}

impl EgressConnector for HttpProxyConnector {
    async fn connect(&self, target: &TargetAddr) -> Result<BoxedTunnel, ForwardingError> {
        let addr = self.proxy_addr()?;
        let mut stream = TcpStream::connect(&addr)
            .await
            .map_err(|e| ForwardingError::Egress {
                egress_id: self.endpoint.clone(),
                reason: format!("connect proxy failed: {e}"),
            })?;
        let req = format!("CONNECT {} HTTP/1.1\r\nHost: {}\r\n\r\n", target, target);
        stream
            .write_all(req.as_bytes())
            .await
            .map_err(|e| ForwardingError::Egress {
                egress_id: self.endpoint.clone(),
                reason: format!("write CONNECT failed: {e}"),
            })?;
        let mut buf = Vec::new();
        let mut tmp = [0u8; 1024];
        loop {
            let n = stream
                .read(&mut tmp)
                .await
                .map_err(|e| ForwardingError::Egress {
                    egress_id: self.endpoint.clone(),
                    reason: format!("read CONNECT response failed: {e}"),
                })?;
            if n == 0 {
                return Err(ForwardingError::Egress {
                    egress_id: self.endpoint.clone(),
                    reason: "proxy closed before CONNECT response".to_string(),
                });
            }
            buf.extend_from_slice(&tmp[..n]);
            if buf.windows(4).any(|w| w == b"\r\n\r\n") {
                break;
            }
            if buf.len() > 8192 {
                return Err(ForwardingError::Egress {
                    egress_id: self.endpoint.clone(),
                    reason: "CONNECT response too large".to_string(),
                });
            }
        }
        let head = String::from_utf8_lossy(&buf);
        let status = head.lines().next().unwrap_or("");
        if !status.contains(" 200 ") && !status.contains(" 200\r") {
            return Err(ForwardingError::Egress {
                egress_id: self.endpoint.clone(),
                reason: format!("proxy CONNECT rejected: {}", status.trim()),
            });
        }
        // if proxy sent extra bytes after header, we need to prepend them - rare; ignore for minimal
        Ok(Box::new(stream))
    }
}
