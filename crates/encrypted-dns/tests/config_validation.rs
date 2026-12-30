use encrypted_dns::{DnsUpstreamKind, EncryptedDnsUpstreamConfig};

#[test]
fn valid_doh_and_dot_configs_pass() {
    let doh = EncryptedDnsUpstreamConfig {
        kind: DnsUpstreamKind::Doh,
        endpoint: "https://dns.example.test/dns-query".into(),
        server_name: "dns.example.test".into(),
        timeout_ms: 1000,
    };
    assert!(doh.validate().is_ok());
    let dot = EncryptedDnsUpstreamConfig {
        kind: DnsUpstreamKind::Dot,
        endpoint: "dns.example.test:853".into(),
        server_name: "dns.example.test".into(),
        timeout_ms: 1000,
    };
    assert!(dot.validate().is_ok());
}

#[test]
fn rejects_invalid_configs() {
    let bad = vec![
        EncryptedDnsUpstreamConfig {
            kind: DnsUpstreamKind::Doh,
            endpoint: "http://dns.example.test/dns-query".into(),
            server_name: "dns.example.test".into(),
            timeout_ms: 1000,
        },
        EncryptedDnsUpstreamConfig {
            kind: DnsUpstreamKind::Doh,
            endpoint: "https://dns.example.test/dns-query".into(),
            server_name: "".into(),
            timeout_ms: 1000,
        },
        EncryptedDnsUpstreamConfig {
            kind: DnsUpstreamKind::Doh,
            endpoint: "https://dns.example.test/dns-query".into(),
            server_name: "dns.example.test".into(),
            timeout_ms: 0,
        },
        EncryptedDnsUpstreamConfig {
            kind: DnsUpstreamKind::Dot,
            endpoint: "dns.example.test".into(),
            server_name: "dns.example.test".into(),
            timeout_ms: 1000,
        },
        EncryptedDnsUpstreamConfig {
            kind: DnsUpstreamKind::Dot,
            endpoint: "udp://dns.example.test:53".into(),
            server_name: "dns.example.test".into(),
            timeout_ms: 1000,
        },
    ];
    for c in bad {
        assert!(c.validate().is_err(), "expected invalid: {:?}", c);
    }
}
