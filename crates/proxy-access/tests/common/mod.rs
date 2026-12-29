#![allow(dead_code)]
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;

pub struct MockHttpsTarget {
    pub url: String,
    pub cert_pem: Vec<u8>,
    pub seen_paths: Arc<Mutex<Vec<String>>>,
    _handle: thread::JoinHandle<()>,
}

impl MockHttpsTarget {
    pub fn start(body: &'static str) -> Self {
        let cert = rcgen::generate_simple_self_signed(vec!["localhost".into()]).unwrap();
        let cert_pem = cert.cert.pem().into_bytes();
        let key_der = cert.key_pair.serialize_der();
        let cert_der = cert.cert.der().to_vec();

        let config = rustls::ServerConfig::builder()
            .with_no_client_auth()
            .with_single_cert(
                vec![rustls::pki_types::CertificateDer::from(cert_der)],
                rustls::pki_types::PrivateKeyDer::try_from(key_der).unwrap(),
            )
            .unwrap();
        let config = Arc::new(config);

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let seen_paths = Arc::new(Mutex::new(Vec::new()));
        let seen_clone = seen_paths.clone();

        let handle = thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(stream) = stream else { break };
                let config = config.clone();
                let seen = seen_clone.clone();
                thread::spawn(move || handle_https_conn(stream, config, seen, body));
            }
        });

        Self {
            url: format!("https://localhost:{}/hello?name=trustlens", addr.port()),
            cert_pem,
            seen_paths,
            _handle: handle,
        }
    }
}

fn handle_https_conn(
    mut stream: TcpStream,
    config: Arc<rustls::ServerConfig>,
    seen: Arc<Mutex<Vec<String>>>,
    body: &'static str,
) {
    let mut conn = match rustls::ServerConnection::new(config) {
        Ok(c) => c,
        Err(_) => return,
    };
    if conn.complete_io(&mut stream).is_err() {
        return;
    }
    // read request (best-effort)
    let mut req_buf = [0u8; 4096];
    let mut tls = rustls::Stream::new(&mut conn, &mut stream);
    let n = tls.read(&mut req_buf).unwrap_or(0);
    let req = String::from_utf8_lossy(&req_buf[..n]);
    if let Some(line) = req.lines().next() {
        // "GET /hello?name=trustlens HTTP/1.1"
        let path = line.split_whitespace().nth(1).unwrap_or("/").to_string();
        seen.lock().unwrap().push(path);
    }
    let resp = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        body.len(),
        body
    );
    let _ = tls.write_all(resp.as_bytes());
    let _ = tls.flush();
}

pub struct MockProxy {
    pub url: String,
    pub hits: Arc<Mutex<Vec<String>>>,
    _handle: thread::JoinHandle<()>,
}

impl MockProxy {
    pub fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let hits = Arc::new(Mutex::new(Vec::new()));
        let hits_clone = hits.clone();
        let handle = thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(stream) = stream else { break };
                let hits = hits_clone.clone();
                thread::spawn(move || handle_proxy_conn(stream, hits));
            }
        });
        Self {
            url: format!("http://127.0.0.1:{}", addr.port()),
            hits,
            _handle: handle,
        }
    }
}

fn handle_proxy_conn(mut client: TcpStream, hits: Arc<Mutex<Vec<String>>>) {
    let mut buf = [0u8; 4096];
    let n = match client.read(&mut buf) {
        Ok(n) if n > 0 => n,
        _ => return,
    };
    let req = String::from_utf8_lossy(&buf[..n]).to_string();
    let first = req.lines().next().unwrap_or("").to_string();
    hits.lock().unwrap().push(first.clone());

    if first.starts_with("CONNECT ") {
        let target = first.split_whitespace().nth(1).unwrap_or("");
        let mut upstream = match TcpStream::connect(target) {
            Ok(s) => s,
            Err(e) => {
                let _ = client.write_all(format!("HTTP/1.1 502 Bad Gateway\r\n\r\n{e}").as_bytes());
                return;
            }
        };
        let _ = client.write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n");
        let mut c2 = match client.try_clone() {
            Ok(s) => s,
            Err(_) => return,
        };
        let mut u2 = match upstream.try_clone() {
            Ok(s) => s,
            Err(_) => return,
        };
        let t1 = thread::spawn(move || {
            let _ = std::io::copy(&mut c2, &mut upstream);
            let _ = upstream.shutdown(std::net::Shutdown::Both);
        });
        let _ = std::io::copy(&mut u2, &mut client);
        let _ = client.shutdown(std::net::Shutdown::Both);
        let _ = t1.join();
    } else {
        let _ = client.write_all(b"HTTP/1.1 400 Bad Request\r\n\r\n");
    }
}

