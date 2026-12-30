use rcgen::{CertifiedKey, generate_simple_self_signed};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use rustls::{ServerConfig, ServerConnection, StreamOwned};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::Arc;
use std::thread;

pub struct TestServer {
    pub addr: String,
    pub server_name: String,
    pub cert_der: CertificateDer<'static>,
    handle: Option<thread::JoinHandle<()>>,
}

impl TestServer {
    pub fn stop(mut self) {
        // server loops on accept with short timeout; dropping listener via thread end is enough
        let _ = self.handle.take();
    }
}

pub fn make_cert(server_name: &str) -> (Vec<CertificateDer<'static>>, PrivateKeyDer<'static>) {
    let CertifiedKey { cert, key_pair } =
        generate_simple_self_signed(vec![server_name.to_string()]).unwrap();
    let certs = vec![cert.der().clone()];
    let key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key_pair.serialize_der()));
    (certs, key)
}

pub fn start_dot_server(server_name: &str, response: Vec<u8>) -> TestServer {
    start_dot_server_with(server_name, move |_req| Some(response.clone()))
}

pub fn start_dot_server_with<F>(server_name: &str, handler: F) -> TestServer
where
    F: Fn(Vec<u8>) -> Option<Vec<u8>> + Send + 'static,
{
    let (certs, key) = make_cert(server_name);
    let cert_der = certs[0].clone();
    let config = ServerConfig::builder()
        .with_no_client_auth()
        .with_single_cert(certs, key)
        .unwrap();
    let config = Arc::new(config);
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    listener.set_nonblocking(false).unwrap();
    let handle = thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else {
                break;
            };
            let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(2)));
            let _ = stream.set_write_timeout(Some(std::time::Duration::from_secs(2)));
            let conn = match ServerConnection::new(config.clone()) {
                Ok(c) => c,
                Err(_) => continue,
            };
            let mut tls = StreamOwned::new(conn, stream);
            if tls.conn.complete_io(&mut tls.sock).is_err() {
                continue;
            }
            // read one query
            let mut len_buf = [0u8; 2];
            if tls.read_exact(&mut len_buf).is_err() {
                continue;
            }
            let len = u16::from_be_bytes(len_buf) as usize;
            let mut req = vec![0u8; len];
            if tls.read_exact(&mut req).is_err() {
                continue;
            }
            if let Some(resp) = handler(req) {
                let mut out = Vec::with_capacity(2 + resp.len());
                out.extend_from_slice(&(resp.len() as u16).to_be_bytes());
                out.extend_from_slice(&resp);
                let _ = tls.write_all(&out);
                let _ = tls.flush();
            }
            // drop closes
            break;
        }
    });
    TestServer {
        addr: addr.to_string(),
        server_name: server_name.to_string(),
        cert_der,
        handle: Some(handle),
    }
}

pub fn start_doh_server(server_name: &str, response: Vec<u8>) -> TestServer {
    start_doh_server_with(server_name, move |_req| Some((200, response.clone())))
}

pub fn start_doh_server_with<F>(server_name: &str, handler: F) -> TestServer
where
    F: Fn(Vec<u8>) -> Option<(u16, Vec<u8>)> + Send + 'static,
{
    let (certs, key) = make_cert(server_name);
    let cert_der = certs[0].clone();
    let config = ServerConfig::builder()
        .with_no_client_auth()
        .with_single_cert(certs, key)
        .unwrap();
    let config = Arc::new(config);
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let handle = thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else {
                break;
            };
            let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(2)));
            let _ = stream.set_write_timeout(Some(std::time::Duration::from_secs(2)));
            let conn = match ServerConnection::new(config.clone()) {
                Ok(c) => c,
                Err(_) => continue,
            };
            let mut tls = StreamOwned::new(conn, stream);
            if tls.conn.complete_io(&mut tls.sock).is_err() {
                continue;
            }
            // read http request (headers + body)
            let mut buf = Vec::new();
            let mut tmp = [0u8; 1024];
            let mut header_end = None;
            let mut content_len = 0usize;
            loop {
                let n = match tls.read(&mut tmp) {
                    Ok(0) => break,
                    Ok(n) => n,
                    Err(_) => break,
                };
                buf.extend_from_slice(&tmp[..n]);
                if header_end.is_none() {
                    if let Some(pos) = find_subseq(&buf, b"\r\n\r\n") {
                        header_end = Some(pos + 4);
                        let headers = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                        for line in headers.lines() {
                            if let Some(v) = line.strip_prefix("content-length:") {
                                content_len = v.trim().parse().unwrap_or(0);
                            }
                        }
                    }
                }
                if let Some(end) = header_end {
                    if buf.len() >= end + content_len {
                        break;
                    }
                }
                if buf.len() > 65536 {
                    break;
                }
            }
            let Some(end) = header_end else {
                continue;
            };
            let body = buf[end..].get(..content_len).unwrap_or(&[]).to_vec();
            if let Some((status, resp_body)) = handler(body) {
                let reason = if status == 200 { "OK" } else { "ERR" };
                let resp = format!(
                    "HTTP/1.1 {status} {reason}\r\nContent-Type: application/dns-message\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    resp_body.len()
                );
                let _ = tls.write_all(resp.as_bytes());
                let _ = tls.write_all(&resp_body);
                let _ = tls.flush();
            }
            break;
        }
    });
    TestServer {
        addr: addr.to_string(),
        server_name: server_name.to_string(),
        cert_der,
        handle: Some(handle),
    }
}

fn find_subseq(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

pub fn root_store(cert: CertificateDer<'static>) -> rustls::RootCertStore {
    let mut roots = rustls::RootCertStore::empty();
    roots.add(cert).unwrap();
    roots
}
