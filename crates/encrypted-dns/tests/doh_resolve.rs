use dns_privacy::{DnsQuery, DnsRecordType, EgressDnsResolver};
use encrypted_dns::{
    DnsExchangeRequest, DnsExchangeResponse, DnsUpstreamKind, EncryptedDnsResolver,
    EncryptedDnsTransport, EncryptedDnsUpstreamConfig, TransportError,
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
        kind: DnsUpstreamKind::Doh,
        endpoint: "https://dns.example.test/dns-query".to_string(),
        server_name: "dns.example.test".to_string(),
        timeout_ms: 1000,
    }
}

fn build_response_for_query(req: &DnsExchangeRequest, ip: &str) -> Vec<u8> {
    let id = u16::from_be_bytes([req.dns_message[0], req.dns_message[1]]);
    // detect qtype
    // qname ends with 0 then qtype
    let mut pos = 12usize;
    while pos < req.dns_message.len() && req.dns_message[pos] != 0 {
        pos += 1 + req.dns_message[pos] as usize;
    }
    pos += 1; // null
    let qtype = u16::from_be_bytes([req.dns_message[pos], req.dns_message[pos + 1]]);
    let mut out = Vec::new();
    out.extend_from_slice(&id.to_be_bytes());
    out.extend_from_slice(&0x8180u16.to_be_bytes());
    out.extend_from_slice(&1u16.to_be_bytes());
    out.extend_from_slice(&1u16.to_be_bytes());
    out.extend_from_slice(&0u16.to_be_bytes());
    out.extend_from_slice(&0u16.to_be_bytes());
    // copy question
    out.extend_from_slice(&req.dns_message[12..pos + 4]);
    // answer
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
fn doh_resolves_a_record_via_encrypted_transport() {
    // use a transport that responds based on request
    struct DynTransport(Arc<Mutex<Vec<DnsExchangeRequest>>>);
    impl EncryptedDnsTransport for DynTransport {
        fn exchange(
            &self,
            req: &DnsExchangeRequest,
        ) -> Result<DnsExchangeResponse, TransportError> {
            self.0.lock().unwrap().push(req.clone());
            let msg = build_response_for_query(req, "1.2.3.4");
            Ok(DnsExchangeResponse { dns_message: msg })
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
                record_type: DnsRecordType::A,
            },
        )
        .unwrap();
    assert_eq!(out, vec!["1.2.3.4".parse::<IpAddr>().unwrap()]);
    let calls = calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].upstream.kind, DnsUpstreamKind::Doh);
    assert_eq!(
        calls[0].upstream.endpoint,
        "https://dns.example.test/dns-query"
    );
    assert_eq!(calls[0].upstream.server_name, "dns.example.test");
    // DoH payload is raw DNS message (application/dns-message body)
    assert!(calls[0].dns_message.len() > 12);
}

#[test]
fn doh_failure_is_fail_closed_and_no_sensitive_leak() {
    let transport = FakeTransport::new(Err(TransportError::IdentityVerificationFailed));
    let resolver = EncryptedDnsResolver::new(upstream(), Arc::new(transport.clone())).unwrap();
    let err = resolver
        .resolve(
            "eg-1",
            &DnsQuery {
                domain: "secret.example.com".into(),
                record_type: DnsRecordType::A,
            },
        )
        .unwrap_err();
    let msg = err.to_string();
    assert!(!msg.to_lowercase().contains("secret"));
    assert!(!msg.to_lowercase().contains("example.com"));
    assert_eq!(transport.calls().len(), 1);

    // timeout / invalid / empty
    let transport2 = FakeTransport::new(Err(TransportError::Timeout));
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

    let transport3 = FakeTransport::new(Ok(DnsExchangeResponse {
        dns_message: vec![0, 1, 2],
    }));
    let resolver3 = EncryptedDnsResolver::new(upstream(), Arc::new(transport3)).unwrap();
    assert!(
        resolver3
            .resolve(
                "eg-1",
                &DnsQuery {
                    domain: "example.com".into(),
                    record_type: DnsRecordType::A
                }
            )
            .is_err()
    );

    let transport4 = FakeTransport::new(Ok(DnsExchangeResponse {
        dns_message: build_empty_response(1),
    }));
    let resolver4 = EncryptedDnsResolver::new(upstream(), Arc::new(transport4)).unwrap();
    assert!(
        resolver4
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

fn build_empty_response(id: u16) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&id.to_be_bytes());
    out.extend_from_slice(&0x8180u16.to_be_bytes());
    out.extend_from_slice(&0u16.to_be_bytes());
    out.extend_from_slice(&0u16.to_be_bytes());
    out.extend_from_slice(&0u16.to_be_bytes());
    out.extend_from_slice(&0u16.to_be_bytes());
    out
}
