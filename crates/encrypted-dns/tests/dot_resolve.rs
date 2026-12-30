use dns_privacy::{DnsQuery, DnsRecordType, EgressDnsResolver};
use encrypted_dns::{
    DnsExchangeRequest, DnsExchangeResponse, DnsUpstreamKind, EncryptedDnsResolver,
    EncryptedDnsTransport, EncryptedDnsUpstreamConfig, TransportError, encode_dot_frame,
};
use std::net::IpAddr;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
struct FakeTransport {
    calls: Arc<Mutex<Vec<DnsExchangeRequest>>>,
    result: Arc<Mutex<Result<DnsExchangeResponse, TransportError>>>,
}
impl FakeTransport {
    fn new(result: Result<DnsExchangeResponse, TransportError>) -> Self {
        Self {
            calls: Arc::new(Mutex::new(vec![])),
            result: Arc::new(Mutex::new(result)),
        }
    }
    fn calls(&self) -> Vec<DnsExchangeRequest> {
        self.calls.lock().unwrap().clone()
    }
}
impl EncryptedDnsTransport for FakeTransport {
    fn exchange(&self, req: &DnsExchangeRequest) -> Result<DnsExchangeResponse, TransportError> {
        self.calls.lock().unwrap().push(req.clone());
        self.result.lock().unwrap().clone()
    }
}

fn upstream() -> EncryptedDnsUpstreamConfig {
    EncryptedDnsUpstreamConfig {
        kind: DnsUpstreamKind::Dot,
        endpoint: "dns.example.test:853".to_string(),
        server_name: "dns.example.test".to_string(),
        timeout_ms: 1000,
    }
}

fn build_response_for_query(req: &DnsExchangeRequest, ip: &str) -> Vec<u8> {
    let id = u16::from_be_bytes([req.dns_message[0], req.dns_message[1]]);
    let mut pos = 12usize;
    while pos < req.dns_message.len() && req.dns_message[pos] != 0 {
        pos += 1 + req.dns_message[pos] as usize;
    }
    pos += 1;
    let qtype = u16::from_be_bytes([req.dns_message[pos], req.dns_message[pos + 1]]);
    let mut out = Vec::new();
    out.extend_from_slice(&id.to_be_bytes());
    out.extend_from_slice(&0x8180u16.to_be_bytes());
    out.extend_from_slice(&1u16.to_be_bytes());
    out.extend_from_slice(&1u16.to_be_bytes());
    out.extend_from_slice(&0u16.to_be_bytes());
    out.extend_from_slice(&0u16.to_be_bytes());
    out.extend_from_slice(&req.dns_message[12..pos + 4]);
    out.extend_from_slice(&0xC00Cu16.to_be_bytes());
    out.extend_from_slice(&qtype.to_be_bytes());
    out.extend_from_slice(&1u16.to_be_bytes());
    out.extend_from_slice(&60u32.to_be_bytes());
    let ip: IpAddr = ip.parse().unwrap();
    match (qtype, ip) {
        (1, IpAddr::V4(v4)) => {
            out.extend_from_slice(&4u16.to_be_bytes());
            out.extend_from_slice(&v4.octets());
        }
        (28, IpAddr::V6(v6)) => {
            out.extend_from_slice(&16u16.to_be_bytes());
            out.extend_from_slice(&v6.octets());
        }
        _ => panic!("mismatch"),
    }
    out
}

#[test]
fn dot_resolves_aaaa_record_via_encrypted_transport() {
    struct DynTransport(Arc<Mutex<Vec<DnsExchangeRequest>>>);
    impl EncryptedDnsTransport for DynTransport {
        fn exchange(
            &self,
            req: &DnsExchangeRequest,
        ) -> Result<DnsExchangeResponse, TransportError> {
            self.0.lock().unwrap().push(req.clone());
            Ok(DnsExchangeResponse {
                dns_message: build_response_for_query(req, "2001:db8::1"),
            })
        }
    }
    let calls = Arc::new(Mutex::new(vec![]));
    let resolver =
        EncryptedDnsResolver::new(upstream(), Arc::new(DynTransport(calls.clone()))).unwrap();
    let out = resolver
        .resolve(
            "eg-1",
            &DnsQuery {
                domain: "example.com".into(),
                record_type: DnsRecordType::AAAA,
            },
        )
        .unwrap();
    assert_eq!(out, vec!["2001:db8::1".parse::<IpAddr>().unwrap()]);
    let calls = calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].upstream.kind, DnsUpstreamKind::Dot);
    assert_eq!(calls[0].upstream.endpoint, "dns.example.test:853");
    // DoT frame is length-prefixed; helper proves framing
    let frame = encode_dot_frame(&calls[0].dns_message).unwrap();
    assert_eq!(
        &frame[..2],
        &(calls[0].dns_message.len() as u16).to_be_bytes()
    );
    assert_eq!(&frame[2..], &calls[0].dns_message[..]);
}

#[test]
fn dot_failure_is_fail_closed() {
    let transport = FakeTransport::new(Err(TransportError::TransportFailure));
    let resolver = EncryptedDnsResolver::new(upstream(), Arc::new(transport.clone())).unwrap();
    assert!(
        resolver
            .resolve(
                "eg-1",
                &DnsQuery {
                    domain: "example.com".into(),
                    record_type: DnsRecordType::A
                }
            )
            .is_err()
    );
    assert_eq!(transport.calls().len(), 1);

    let transport2 = FakeTransport::new(Ok(DnsExchangeResponse {
        dns_message: vec![0, 0, 0],
    }));
    let resolver2 = EncryptedDnsResolver::new(upstream(), Arc::new(transport2)).unwrap();
    assert!(
        resolver2
            .resolve(
                "eg-1",
                &DnsQuery {
                    domain: "example.com".into(),
                    record_type: DnsRecordType::A
                }
            )
            .is_err()
    );
}
