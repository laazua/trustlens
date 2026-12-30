#![allow(dead_code)]
use gateway_entry::{BoxedTunnel, EgressConnector, ForwardingError, TargetAddr};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use tokio::net::TcpStream as TokioTcpStream;

#[derive(Clone)]
pub struct FakeEgress {
    pub id: String,
    pub fail: bool,
    pub calls: Arc<Mutex<Vec<String>>>,
    pub fixed_target: Option<String>,
}

impl FakeEgress {
    pub fn ok(id: &str) -> Self {
        Self {
            id: id.to_string(),
            fail: false,
            calls: Arc::new(Mutex::new(Vec::new())),
            fixed_target: None,
        }
    }
    pub fn failing(id: &str) -> Self {
        Self {
            id: id.to_string(),
            fail: true,
            calls: Arc::new(Mutex::new(Vec::new())),
            fixed_target: None,
        }
    }
    pub fn ok_to(id: &str, fixed_target: String) -> Self {
        Self {
            id: id.to_string(),
            fail: false,
            calls: Arc::new(Mutex::new(Vec::new())),
            fixed_target: Some(fixed_target),
        }
    }
}

impl EgressConnector for FakeEgress {
    fn connect(
        &self,
        target: &TargetAddr,
    ) -> impl std::future::Future<Output = Result<BoxedTunnel, ForwardingError>> + Send {
        let id = self.id.clone();
        let fail = self.fail;
        let calls = self.calls.clone();
        let target_s = target.to_string();
        let dial = self
            .fixed_target
            .clone()
            .unwrap_or_else(|| target_s.clone());
        async move {
            calls.lock().unwrap().push(target_s.clone());
            if fail {
                return Err(ForwardingError::Egress {
                    egress_id: id,
                    reason: "egress unavailable".to_string(),
                });
            }
            let std_stream =
                std::net::TcpStream::connect(&dial).map_err(|e| ForwardingError::Target {
                    target: dial.clone(),
                    reason: format!("connect failed: {e}"),
                })?;
            std_stream
                .set_nonblocking(true)
                .map_err(|e| ForwardingError::Target {
                    target: dial.clone(),
                    reason: e.to_string(),
                })?;
            let stream =
                TokioTcpStream::from_std(std_stream).map_err(|e| ForwardingError::Target {
                    target: dial.clone(),
                    reason: e.to_string(),
                })?;
            Ok(Box::new(stream) as BoxedTunnel)
        }
    }
}

pub struct MockHttpTarget {
    pub host: String,
    pub port: u16,
    pub hits: Arc<Mutex<Vec<String>>>,
    pub requests: Arc<Mutex<Vec<String>>>,
    _handle: thread::JoinHandle<()>,
}

impl MockHttpTarget {
    pub fn start(body: &'static str) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let hits = Arc::new(Mutex::new(Vec::new()));
        let requests = Arc::new(Mutex::new(Vec::new()));
        let hits2 = hits.clone();
        let reqs2 = requests.clone();
        let handle = thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { break };
                let hits = hits2.clone();
                let reqs = reqs2.clone();
                let body = body;
                thread::spawn(move || {
                    let mut buf = [0u8; 16384];
                    let mut n = 0;
                    // read until we get full headers (or EOF/limit)
                    loop {
                        match stream.read(&mut buf[n..]) {
                            Ok(0) | Err(_) => break,
                            Ok(m) => {
                                n += m;
                                if n >= 4 && buf[..n].windows(4).any(|w| w == b"\r\n\r\n") {
                                    // try to read body if content-length present
                                    let head = String::from_utf8_lossy(&buf[..n]).to_string();
                                    let cl = head
                                        .lines()
                                        .skip(1)
                                        .find_map(|l| {
                                            let lower = l.to_ascii_lowercase();
                                            if lower.starts_with("content-length:") {
                                                l.split(':').nth(1)?.trim().parse::<usize>().ok()
                                            } else {
                                                None
                                            }
                                        })
                                        .unwrap_or(0);
                                    let header_end = buf[..n]
                                        .windows(4)
                                        .position(|w| w == b"\r\n\r\n")
                                        .map(|p| p + 4)
                                        .unwrap_or(n);
                                    let need = header_end + cl;
                                    while n < need && n < buf.len() {
                                        match stream.read(&mut buf[n..]) {
                                            Ok(0) | Err(_) => break,
                                            Ok(m2) => n += m2,
                                        }
                                    }
                                    break;
                                }
                                if n >= buf.len() {
                                    break;
                                }
                            }
                        }
                    }
                    let req = String::from_utf8_lossy(&buf[..n]).to_string();
                    reqs.lock().unwrap().push(req.clone());
                    if let Some(line) = req.lines().next() {
                        let path = line.split_whitespace().nth(1).unwrap_or("/").to_string();
                        hits.lock().unwrap().push(path);
                    }
                    let resp = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        body.len(),
                        body
                    );
                    let _ = stream.write_all(resp.as_bytes());
                });
            }
        });
        Self {
            host: "127.0.0.1".to_string(),
            port: addr.port(),
            hits,
            requests,
            _handle: handle,
        }
    }

    pub fn addr(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }

    pub fn url(&self, path_and_query: &str) -> String {
        format!("http://{}:{}{}", self.host, self.port, path_and_query)
    }

    pub fn last_request(&self) -> String {
        self.requests
            .lock()
            .unwrap()
            .last()
            .cloned()
            .unwrap_or_default()
    }
}

pub fn send_raw(addr: &str, req: &str) -> String {
    let mut s = TcpStream::connect(addr).unwrap();
    s.write_all(req.as_bytes()).unwrap();
    s.shutdown(std::net::Shutdown::Write).ok();
    let mut out = String::new();
    let _ = s.read_to_string(&mut out);
    out
}

pub fn send_raw_bytes(addr: &str, req: &[u8]) -> Vec<u8> {
    let mut s = TcpStream::connect(addr).unwrap();
    s.write_all(req).unwrap();
    s.shutdown(std::net::Shutdown::Write).ok();
    let mut out = Vec::new();
    let _ = s.read_to_end(&mut out);
    out
}

pub fn send_http_proxy_get(proxy_addr: &str, target_host: &str, path: &str) -> String {
    let req = format!(
        "GET http://{}{} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n",
        target_host, path, target_host
    );
    send_raw(proxy_addr, &req)
}
