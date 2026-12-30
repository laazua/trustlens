mod common;

use dns_privacy::{DnsOutcome, DnsPrivacyError, DnsQuery, DnsRecordType, DnsResolutionResult};
use gateway_entry::{DnsRuntimeSettings, EntryState, GatewayEntry, RoutedGatewayEntryConfig};
use std::net::{IpAddr, SocketAddr, UdpSocket as StdUdp};
use std::sync::Arc;
use std::time::Duration;

struct FakeHandler {
    result: Result<DnsOutcome, DnsPrivacyError>,
}
impl gateway_entry::DnsQueryHandler for FakeHandler {
    fn handle(&self, _query: &DnsQuery) -> Result<DnsOutcome, DnsPrivacyError> {
        self.result.clone()
    }
}

fn base_cfg_with_dns(handler: Arc<dyn gateway_entry::DnsQueryHandler>) -> RoutedGatewayEntryConfig {
    let policy = domain_egress_policy::DomainEgressPolicy {
        rules: vec![],
        default_egress_binding_id: Some("egress-1".to_string()),
    };
    let mut cfg = RoutedGatewayEntryConfig::new(
        "127.0.0.1:0",
        policy,
        vec![gateway_entry::EgressBinding::http_proxy(
            "egress-1",
            "http://127.0.0.1:1",
        )],
    );
    cfg.dns_runtime = Some(DnsRuntimeSettings {
        listen_addr: "127.0.0.1:0".to_string(),
        handler,
    });
    cfg
}

fn build_query(id: u16, domain: &str, qtype: u16) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&id.to_be_bytes());
    out.extend_from_slice(&0x0100u16.to_be_bytes());
    out.extend_from_slice(&1u16.to_be_bytes());
    out.extend_from_slice(&0u16.to_be_bytes());
    out.extend_from_slice(&0u16.to_be_bytes());
    out.extend_from_slice(&0u16.to_be_bytes());
    for label in domain.split('.') {
        out.push(label.len() as u8);
        out.extend_from_slice(label.as_bytes());
    }
    out.push(0);
    out.extend_from_slice(&qtype.to_be_bytes());
    out.extend_from_slice(&1u16.to_be_bytes());
    out
}

fn parse_answers(packet: &[u8]) -> (u16, u16, Vec<IpAddr>) {
    // (flags, ancount, ips)
    let flags = u16::from_be_bytes([packet[2], packet[3]]);
    let an = u16::from_be_bytes([packet[6], packet[7]]);
    let mut pos = 12usize;
    // skip question
    while pos < packet.len() && packet[pos] != 0 {
        pos += 1 + packet[pos] as usize;
    }
    pos += 1 + 4;
    let mut ips = Vec::new();
    for _ in 0..an {
        if pos + 12 > packet.len() {
            break;
        }
        if packet[pos] & 0xC0 == 0xC0 {
            pos += 2;
        } else {
            while pos < packet.len() && packet[pos] != 0 {
                pos += 1 + packet[pos] as usize;
            }
            pos += 1;
        }
        let rtype = u16::from_be_bytes([packet[pos], packet[pos + 1]]);
        pos += 8;
        let rdlen = u16::from_be_bytes([packet[pos], packet[pos + 1]]) as usize;
        pos += 2;
        if pos + rdlen > packet.len() {
            break;
        }
        let rdata = &packet[pos..pos + rdlen];
        match (rtype, rdlen) {
            (1, 4) => ips.push(IpAddr::V4(std::net::Ipv4Addr::new(
                rdata[0], rdata[1], rdata[2], rdata[3],
            ))),
            (28, 16) => {
                let mut b = [0u8; 16];
                b.copy_from_slice(rdata);
                ips.push(IpAddr::V6(std::net::Ipv6Addr::from(b)));
            }
            _ => {}
        }
        pos += rdlen;
    }
    (flags, an, ips)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dns_runtime_resolves_protected_domain_and_rejects_unprotected() {
    // handler returns success for example.com A, NotIntercepted for other
    struct H;
    impl gateway_entry::DnsQueryHandler for H {
        fn handle(&self, query: &DnsQuery) -> Result<DnsOutcome, DnsPrivacyError> {
            if query.domain == "example.com" && query.record_type == DnsRecordType::A {
                return Ok(DnsOutcome::Intercepted(DnsResolutionResult {
                    egress_binding_id: "egress-1".into(),
                    addresses: vec!["1.2.3.4".parse().unwrap()],
                }));
            }
            if query.domain == "example.com" && query.record_type == DnsRecordType::AAAA {
                return Ok(DnsOutcome::Intercepted(DnsResolutionResult {
                    egress_binding_id: "egress-1".into(),
                    addresses: vec!["2001:db8::1".parse().unwrap()],
                }));
            }
            Ok(DnsOutcome::NotIntercepted)
        }
    }
    let mut cfg = base_cfg_with_dns(Arc::new(H));
    // we need to know bound addr; use port 0 and read back? our serve binds inside entry but we don't expose it.
    // So pick a free port.
    let port = {
        let s = StdUdp::bind("127.0.0.1:0").unwrap();
        let p = s.local_addr().unwrap().port();
        drop(s);
        p
    };
    cfg.dns_runtime.as_mut().unwrap().listen_addr = format!("127.0.0.1:{port}");

    let connectors = std::collections::HashMap::from([(
        "egress-1".to_string(),
        common::FakeEgress::ok_to("egress-1", "127.0.0.1:9".to_string()),
    )]);
    let mut entry = GatewayEntry::new(cfg, connectors).unwrap();
    entry.start().await.unwrap();

    let sock = StdUdp::bind("127.0.0.1:0").unwrap();
    sock.set_read_timeout(Some(Duration::from_secs(1))).unwrap();
    let dns_addr: SocketAddr = format!("127.0.0.1:{port}").parse().unwrap();

    // A success
    sock.send_to(&build_query(0x1234, "example.com", 1), dns_addr)
        .unwrap();
    let mut buf = [0u8; 1500];
    let (n, _) = sock.recv_from(&mut buf).unwrap();
    let (flags, an, ips) = parse_answers(&buf[..n]);
    assert_eq!(flags & 0x000F, 0); // NOERROR
    assert_eq!(an, 1);
    assert_eq!(ips, vec!["1.2.3.4".parse::<IpAddr>().unwrap()]);

    // AAAA success
    sock.send_to(&build_query(0x1235, "example.com", 28), dns_addr)
        .unwrap();
    let (n, _) = sock.recv_from(&mut buf).unwrap();
    let (flags, an, ips) = parse_answers(&buf[..n]);
    assert_eq!(flags & 0x000F, 0);
    assert_eq!(an, 1);
    assert_eq!(ips, vec!["2001:db8::1".parse::<IpAddr>().unwrap()]);

    // unprotected => REFUSED
    sock.send_to(&build_query(0x1236, "other.test", 1), dns_addr)
        .unwrap();
    let (n, _) = sock.recv_from(&mut buf).unwrap();
    let (flags, _an, ips) = parse_answers(&buf[..n]);
    assert_eq!(flags & 0x000F, 5); // REFUSED
    assert!(ips.is_empty());

    entry.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dns_runtime_rejects_invalid_and_failure_and_releases_port() {
    struct H;
    impl gateway_entry::DnsQueryHandler for H {
        fn handle(&self, query: &DnsQuery) -> Result<DnsOutcome, DnsPrivacyError> {
            if query.domain == "fail.example.com" {
                return Err(DnsPrivacyError::ResolveFailed);
            }
            Ok(DnsOutcome::NotIntercepted)
        }
    }
    let mut cfg = base_cfg_with_dns(Arc::new(H));
    let port = {
        let s = StdUdp::bind("127.0.0.1:0").unwrap();
        let p = s.local_addr().unwrap().port();
        drop(s);
        p
    };
    cfg.dns_runtime.as_mut().unwrap().listen_addr = format!("127.0.0.1:{port}");
    let connectors = std::collections::HashMap::from([(
        "egress-1".to_string(),
        common::FakeEgress::ok_to("egress-1", "127.0.0.1:9".to_string()),
    )]);
    let mut entry = GatewayEntry::new(cfg.clone(), connectors).unwrap();
    entry.start().await.unwrap();

    let sock = StdUdp::bind("127.0.0.1:0").unwrap();
    sock.set_read_timeout(Some(Duration::from_secs(1))).unwrap();
    let dns_addr: SocketAddr = format!("127.0.0.1:{port}").parse().unwrap();

    // invalid packet => FORMERR
    sock.send_to(&[0x12, 0x34, 0x00], dns_addr).unwrap();
    let mut buf = [0u8; 1500];
    let (n, _) = sock.recv_from(&mut buf).unwrap();
    let flags = u16::from_be_bytes([buf[2], buf[3]]);
    assert_eq!(flags & 0x000F, 1); // FORMERR

    // resolver failure => SERVFAIL
    sock.send_to(&build_query(0x9999, "fail.example.com", 1), dns_addr)
        .unwrap();
    let (n, _) = sock.recv_from(&mut buf).unwrap();
    let flags = u16::from_be_bytes([buf[2], buf[3]]);
    assert_eq!(flags & 0x000F, 2); // SERVFAIL

    entry.stop().await.unwrap();
    // port released
    let rebind = StdUdp::bind(format!("127.0.0.1:{port}"));
    assert!(rebind.is_ok());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dns_runtime_bind_failure_cleans_started_health_tasks() {
    use gateway_entry::model::{EgressHealthState, HealthRefresher, HealthSchedule, HealthView};
    use std::future::Future;
    use std::pin::Pin;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct H;
    impl gateway_entry::DnsQueryHandler for H {
        fn handle(&self, _query: &DnsQuery) -> Result<DnsOutcome, DnsPrivacyError> {
            Ok(DnsOutcome::NotIntercepted)
        }
    }
    struct CountingRefresher(Arc<AtomicUsize>);
    impl HealthView for CountingRefresher {
        fn health_status(&self, _egress_id: &str) -> EgressHealthState {
            EgressHealthState::Healthy
        }
    }
    impl HealthRefresher for CountingRefresher {
        fn refresh<'a>(
            &'a self,
            _egress_ids: &'a [String],
        ) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>> {
            Box::pin(async move {
                self.0.fetch_add(1, Ordering::Relaxed);
            })
        }
    }

    // occupy dns port
    let occupied = StdUdp::bind("127.0.0.1:0").unwrap();
    let dns_port = occupied.local_addr().unwrap().port();

    let policy = domain_egress_policy::DomainEgressPolicy {
        rules: vec![],
        default_egress_binding_id: Some("egress-1".to_string()),
    };
    let mut cfg = RoutedGatewayEntryConfig::new(
        "127.0.0.1:0",
        policy,
        vec![gateway_entry::EgressBinding::http_proxy(
            "egress-1",
            "http://127.0.0.1:1",
        )],
    );
    cfg.dns_runtime = Some(DnsRuntimeSettings {
        listen_addr: format!("127.0.0.1:{dns_port}"),
        handler: Arc::new(H),
    });
    let calls = Arc::new(AtomicUsize::new(0));
    let refresher = Arc::new(CountingRefresher(calls.clone()));
    cfg.health_view = Some(refresher.clone());
    cfg.health_refresher = Some(refresher);
    cfg.health_schedule = Some(HealthSchedule {
        interval: Duration::from_millis(10),
        egress_ids: vec!["egress-1".to_string()],
    });

    let connectors = std::collections::HashMap::from([(
        "egress-1".to_string(),
        common::FakeEgress::ok_to("egress-1", "127.0.0.1:9".to_string()),
    )]);
    let mut entry = GatewayEntry::new(cfg, connectors).unwrap();
    let err = entry.start().await.unwrap_err();
    assert!(err.to_string().contains("dns bind failed"));

    // start 失败后应已回滚已启动的 health 任务（无需调用 stop）
    tokio::time::sleep(Duration::from_millis(30)).await;
    let after = calls.load(Ordering::Relaxed);
    tokio::time::sleep(Duration::from_millis(60)).await;
    let after2 = calls.load(Ordering::Relaxed);
    assert_eq!(
        after, after2,
        "health task should be stopped after failed start"
    );
    // 仍可安全 stop
    entry.stop().await.unwrap();
    drop(occupied);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dns_runtime_uses_real_transport_with_local_dot_upstream() {
    use encrypted_dns::{DnsUpstreamKind, EncryptedDnsUpstreamConfig, RealEncryptedDnsTransport};
    use rcgen::{CertifiedKey, generate_simple_self_signed};
    use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
    use rustls::{ServerConfig, ServerConnection, StreamOwned};
    use std::io::{Read, Write};
    use std::net::TcpListener as StdTcpListener;

    let CertifiedKey { cert, key_pair } =
        generate_simple_self_signed(vec!["localhost".to_string()]).unwrap();
    let cert_der = cert.der().clone();
    let key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key_pair.serialize_der()));
    let server_config = Arc::new(
        ServerConfig::builder()
            .with_no_client_auth()
            .with_single_cert(vec![cert_der.clone()], key)
            .unwrap(),
    );
    let listener = StdTcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    std::thread::spawn(move || {
        if let Ok((stream, _)) = listener.accept() {
            let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
            let mut tls = StreamOwned::new(ServerConnection::new(server_config).unwrap(), stream);
            let _ = tls.conn.complete_io(&mut tls.sock);
            let mut len_buf = [0u8; 2];
            if tls.read_exact(&mut len_buf).is_ok() {
                let len = u16::from_be_bytes(len_buf) as usize;
                let mut req = vec![0u8; len];
                if tls.read_exact(&mut req).is_ok() {
                    // build response from request id
                    let id = u16::from_be_bytes([req[0], req[1]]);
                    let mut resp = Vec::new();
                    resp.extend_from_slice(&id.to_be_bytes());
                    resp.extend_from_slice(&0x8180u16.to_be_bytes());
                    resp.extend_from_slice(&1u16.to_be_bytes());
                    resp.extend_from_slice(&1u16.to_be_bytes());
                    resp.extend_from_slice(&0u16.to_be_bytes());
                    resp.extend_from_slice(&0u16.to_be_bytes());
                    resp.extend_from_slice(&req[12..]); // question
                    resp.extend_from_slice(&[
                        0xC0, 0x0C, 0x00, 0x01, 0x00, 0x01, 0, 0, 0, 60, 0, 4, 1, 2, 3, 4,
                    ]);
                    let mut out = Vec::new();
                    out.extend_from_slice(&(resp.len() as u16).to_be_bytes());
                    out.extend_from_slice(&resp);
                    let _ = tls.write_all(&out);
                    let _ = tls.flush();
                }
            }
        }
    });

    let mut roots = rustls::RootCertStore::empty();
    roots.add(cert_der).unwrap();
    let transport = RealEncryptedDnsTransport::with_roots(roots);
    let resolver = encrypted_dns::EncryptedDnsResolver::new(
        EncryptedDnsUpstreamConfig {
            kind: DnsUpstreamKind::Dot,
            endpoint: addr.to_string(),
            server_name: "localhost".to_string(),
            timeout_ms: 1000,
        },
        Arc::new(transport),
    )
    .unwrap();
    let matcher = dns_privacy::ProtectedDomainMatcher::new(&dns_privacy::DnsPrivacyConfig {
        protected_domains: vec!["example.com".to_string()],
    })
    .unwrap();
    let policy = Arc::new(domain_egress_policy::DomainEgressPolicy {
        rules: vec![],
        default_egress_binding_id: Some("egress-1".to_string()),
    });
    let bindings = Arc::new(egress_binding::EgressBindingsConfig {
        bindings: vec![egress_binding::EgressBinding {
            id: "egress-1".to_string(),
            kind: egress_binding::EgressKind::HttpProxy,
            endpoint: "http://127.0.0.1:3128".to_string(),
            enabled: true,
        }],
    });
    let service = Arc::new(dns_privacy::DnsPrivacyService::new(
        matcher,
        policy,
        bindings,
        Arc::new(resolver),
    ));

    let mut cfg = RoutedGatewayEntryConfig::new(
        "127.0.0.1:0",
        domain_egress_policy::DomainEgressPolicy {
            rules: vec![],
            default_egress_binding_id: Some("egress-1".to_string()),
        },
        vec![gateway_entry::EgressBinding::http_proxy(
            "egress-1",
            "http://127.0.0.1:1",
        )],
    );
    let port = {
        let s = StdUdp::bind("127.0.0.1:0").unwrap();
        let p = s.local_addr().unwrap().port();
        drop(s);
        p
    };
    cfg.dns_runtime = Some(DnsRuntimeSettings {
        listen_addr: format!("127.0.0.1:{port}"),
        handler: service,
    });

    let connectors = std::collections::HashMap::from([(
        "egress-1".to_string(),
        common::FakeEgress::ok_to("egress-1", "127.0.0.1:9".to_string()),
    )]);
    let mut entry = GatewayEntry::new(cfg, connectors).unwrap();
    entry.start().await.unwrap();

    let sock = StdUdp::bind("127.0.0.1:0").unwrap();
    sock.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    sock.send_to(
        &build_query(0x2222, "example.com", 1),
        format!("127.0.0.1:{port}"),
    )
    .unwrap();
    let mut buf = [0u8; 1500];
    let (n, _) = sock.recv_from(&mut buf).unwrap();
    let (flags, _an, ips) = parse_answers(&buf[..n]);
    assert_eq!(flags & 0x000F, 0);
    assert_eq!(ips, vec!["1.2.3.4".parse::<IpAddr>().unwrap()]);

    entry.stop().await.unwrap();
}
