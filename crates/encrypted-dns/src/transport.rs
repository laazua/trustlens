use crate::config::{DnsUpstreamKind, EncryptedDnsUpstreamConfig};
use crate::error::TransportError;
use rustls::pki_types::ServerName;
use rustls::{ClientConfig, ClientConnection, RootCertStore, StreamOwned};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::Arc;
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DnsExchangeRequest {
    pub upstream: EncryptedDnsUpstreamConfig,
    pub dns_message: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DnsExchangeResponse {
    pub dns_message: Vec<u8>,
}

pub trait EncryptedDnsTransport: Send + Sync {
    fn exchange(&self, req: &DnsExchangeRequest) -> Result<DnsExchangeResponse, TransportError>;
}

pub fn encode_dot_frame(dns_message: &[u8]) -> Result<Vec<u8>, TransportError> {
    if dns_message.len() > u16::MAX as usize {
        return Err(TransportError::InvalidResponse);
    }
    let mut out = Vec::with_capacity(2 + dns_message.len());
    out.extend_from_slice(&(dns_message.len() as u16).to_be_bytes());
    out.extend_from_slice(dns_message);
    Ok(out)
}

#[derive(Debug, Default, Clone)]
pub struct FailClosedTransport;

impl EncryptedDnsTransport for FailClosedTransport {
    fn exchange(&self, _req: &DnsExchangeRequest) -> Result<DnsExchangeResponse, TransportError> {
        Err(TransportError::TransportFailure)
    }
}

#[derive(Clone)]
pub struct RealEncryptedDnsTransport {
    client_config: Arc<ClientConfig>,
}

impl RealEncryptedDnsTransport {
    pub fn new() -> Result<Self, TransportError> {
        let mut roots = RootCertStore::empty();
        roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
        Self::with_root_store(roots)
    }

    pub fn with_roots(roots: RootCertStore) -> Self {
        Self::with_root_store(roots).expect("valid roots")
    }

    fn with_root_store(roots: RootCertStore) -> Result<Self, TransportError> {
        let config = ClientConfig::builder()
            .with_root_certificates(roots)
            .with_no_client_auth();
        Ok(Self {
            client_config: Arc::new(config),
        })
    }
}

impl EncryptedDnsTransport for RealEncryptedDnsTransport {
    fn exchange(&self, req: &DnsExchangeRequest) -> Result<DnsExchangeResponse, TransportError> {
        req.upstream
            .validate()
            .map_err(|_| TransportError::TransportFailure)?;
        match req.upstream.kind {
            DnsUpstreamKind::Dot => self.exchange_dot(req),
            DnsUpstreamKind::Doh => self.exchange_doh(req),
        }
    }
}

impl RealEncryptedDnsTransport {
    fn connect_tls(
        &self,
        addr: &str,
        server_name: &str,
        timeout: Duration,
    ) -> Result<StreamOwned<ClientConnection, TcpStream>, TransportError> {
        let server_name = ServerName::try_from(server_name.to_string())
            .map_err(|_| TransportError::IdentityVerificationFailed)?;
        let stream = TcpStream::connect(addr).map_err(map_io_err)?;
        stream
            .set_read_timeout(Some(timeout))
            .map_err(|_| TransportError::TransportFailure)?;
        stream
            .set_write_timeout(Some(timeout))
            .map_err(|_| TransportError::TransportFailure)?;
        let conn = ClientConnection::new(self.client_config.clone(), server_name)
            .map_err(|_| TransportError::TransportFailure)?;
        let mut tls = StreamOwned::new(conn, stream);
        // complete handshake
        while tls.conn.is_handshaking() {
            tls.conn
                .complete_io(&mut tls.sock)
                .map_err(map_tls_io_err)?;
        }
        Ok(tls)
    }

    fn exchange_dot(
        &self,
        req: &DnsExchangeRequest,
    ) -> Result<DnsExchangeResponse, TransportError> {
        let timeout = Duration::from_millis(req.upstream.timeout_ms);
        let addr = req.upstream.normalized_endpoint();
        let mut tls = self.connect_tls(&addr, &req.upstream.server_name, timeout)?;
        let frame = encode_dot_frame(&req.dns_message)?;
        tls.write_all(&frame).map_err(map_tls_io_err)?;
        tls.flush().map_err(map_tls_io_err)?;
        let mut len_buf = [0u8; 2];
        tls.read_exact(&mut len_buf).map_err(map_tls_io_err)?;
        let len = u16::from_be_bytes(len_buf) as usize;
        if len == 0 {
            return Err(TransportError::InvalidResponse);
        }
        let mut msg = vec![0u8; len];
        tls.read_exact(&mut msg).map_err(map_tls_io_err)?;
        if msg.is_empty() {
            return Err(TransportError::InvalidResponse);
        }
        Ok(DnsExchangeResponse { dns_message: msg })
    }

    fn exchange_doh(
        &self,
        req: &DnsExchangeRequest,
    ) -> Result<DnsExchangeResponse, TransportError> {
        let timeout = Duration::from_millis(req.upstream.timeout_ms);
        let (host_port, path, host_for_sni) = parse_https_endpoint(&req.upstream.endpoint)?;
        let sni = if req.upstream.server_name.trim().is_empty() {
            host_for_sni.as_str()
        } else {
            req.upstream.server_name.as_str()
        };
        let mut tls = self.connect_tls(&host_port, sni, timeout)?;
        let body = &req.dns_message;
        let req_text = format!(
            "POST {} HTTP/1.1\r\nHost: {}\r\nContent-Type: application/dns-message\r\nAccept: application/dns-message\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            path,
            host_for_sni,
            body.len()
        );
        tls.write_all(req_text.as_bytes()).map_err(map_tls_io_err)?;
        tls.write_all(body).map_err(map_tls_io_err)?;
        tls.flush().map_err(map_tls_io_err)?;

        let mut buf = Vec::new();
        let mut tmp = [0u8; 4096];
        loop {
            match tls.read(&mut tmp) {
                Ok(0) => break,
                Ok(n) => {
                    buf.extend_from_slice(&tmp[..n]);
                    if buf.len() > 1024 * 1024 {
                        return Err(TransportError::InvalidResponse);
                    }
                    if let Some(resp) = try_parse_http_response(&buf)? {
                        return Ok(resp);
                    }
                }
                Err(e) => return Err(map_tls_io_err(e)),
            }
        }
        // connection closed: try parse what we have
        if let Some(resp) = try_parse_http_response(&buf)? {
            return Ok(resp);
        }
        parse_http_response_eof(&buf)
    }
}

fn parse_https_endpoint(endpoint: &str) -> Result<(String, String, String), TransportError> {
    let rest = endpoint
        .trim()
        .strip_prefix("https://")
        .ok_or(TransportError::TransportFailure)?;
    let (authority, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    if authority.is_empty() {
        return Err(TransportError::TransportFailure);
    }
    let host_for_sni = authority.split(':').next().unwrap_or(authority).to_string();
    let host_port = if authority.contains(':') {
        authority.to_string()
    } else {
        format!("{authority}:443")
    };
    let path = if path.is_empty() {
        "/".to_string()
    } else {
        path.to_string()
    };
    Ok((host_port, path, host_for_sni))
}

fn parse_http_headers(
    buf: &[u8],
) -> Result<Option<(u16, Option<usize>, bool, usize)>, TransportError> {
    let Some(pos) = find_subseq(buf, b"\r\n\r\n") else {
        return Ok(None);
    };
    let header_end = pos + 4;
    let headers = String::from_utf8_lossy(&buf[..pos]);
    let mut lines = headers.lines();
    let status_line = lines.next().ok_or(TransportError::InvalidResponse)?;
    let status = status_line
        .split_whitespace()
        .nth(1)
        .ok_or(TransportError::InvalidResponse)?;
    let status: u16 = status
        .parse()
        .map_err(|_| TransportError::InvalidResponse)?;
    let mut content_len: Option<usize> = None;
    let mut chunked = false;
    for line in lines {
        let lower = line.to_ascii_lowercase();
        if let Some(v) = lower.strip_prefix("content-length:") {
            content_len = v.trim().parse().ok();
        }
        if lower.starts_with("transfer-encoding:") && lower.contains("chunked") {
            chunked = true;
        }
    }
    Ok(Some((status, content_len, chunked, header_end)))
}

fn try_parse_http_response(buf: &[u8]) -> Result<Option<DnsExchangeResponse>, TransportError> {
    let Some((status, content_len, chunked, header_end)) = parse_http_headers(buf)? else {
        return Ok(None);
    };
    if status != 200 {
        if let Some(cl) = content_len {
            if buf.len() < header_end + cl {
                return Ok(None);
            }
        }
        return Err(TransportError::InvalidResponse);
    }
    let body = if chunked {
        decode_chunked(&buf[header_end..])?
    } else if let Some(cl) = content_len {
        if buf.len() < header_end + cl {
            return Ok(None);
        }
        buf[header_end..header_end + cl].to_vec()
    } else {
        return Ok(None);
    };
    if body.is_empty() {
        return Err(TransportError::InvalidResponse);
    }
    Ok(Some(DnsExchangeResponse { dns_message: body }))
}

fn parse_http_response_eof(buf: &[u8]) -> Result<DnsExchangeResponse, TransportError> {
    let Some((status, content_len, chunked, header_end)) = parse_http_headers(buf)? else {
        return Err(TransportError::InvalidResponse);
    };
    if status != 200 {
        return Err(TransportError::InvalidResponse);
    }
    let body = if chunked {
        decode_chunked(&buf[header_end..])?
    } else if let Some(cl) = content_len {
        if buf.len() < header_end + cl {
            return Err(TransportError::InvalidResponse);
        }
        buf[header_end..header_end + cl].to_vec()
    } else {
        buf[header_end..].to_vec()
    };
    if body.is_empty() {
        return Err(TransportError::InvalidResponse);
    }
    Ok(DnsExchangeResponse { dns_message: body })
}

fn decode_chunked(data: &[u8]) -> Result<Vec<u8>, TransportError> {
    let mut out = Vec::new();
    let mut i = 0usize;
    loop {
        // read size line
        let Some(line_end) = find_subseq(&data[i..], b"\r\n") else {
            return Err(TransportError::InvalidResponse);
        };
        let line = &data[i..i + line_end];
        let size_str = String::from_utf8_lossy(line);
        let size_str = size_str.split(';').next().unwrap_or("").trim();
        let size =
            usize::from_str_radix(size_str, 16).map_err(|_| TransportError::InvalidResponse)?;
        i += line_end + 2;
        if size == 0 {
            return Ok(out);
        }
        if i + size + 2 > data.len() {
            return Err(TransportError::InvalidResponse);
        }
        out.extend_from_slice(&data[i..i + size]);
        i += size + 2; // skip data + CRLF
    }
}

fn find_subseq(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

fn map_io_err(e: std::io::Error) -> TransportError {
    match e.kind() {
        std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock => TransportError::Timeout,
        _ => TransportError::TransportFailure,
    }
}

fn map_tls_io_err(e: std::io::Error) -> TransportError {
    if let Some(inner) = e.get_ref() {
        if inner.downcast_ref::<rustls::Error>().is_some() {
            let msg = inner.to_string().to_lowercase();
            if msg.contains("cert")
                || msg.contains("invaliddnsname")
                || msg.contains("name")
                || msg.contains("verify")
            {
                return TransportError::IdentityVerificationFailed;
            }
            return TransportError::TransportFailure;
        }
    }
    match e.kind() {
        std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock => TransportError::Timeout,
        _ => TransportError::TransportFailure,
    }
}
