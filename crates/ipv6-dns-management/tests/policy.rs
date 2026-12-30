use ipv6_dns_management::{DnsRecordType, Ipv6DnsMode, Ipv6DnsPolicy, evaluate};

#[test]
fn aaaa_blocked_by_default() {
    let p = Ipv6DnsPolicy::default();
    let d = evaluate(&p, DnsRecordType::AAAA);
    assert!(!d.allowed);
    assert_eq!(d.mode, Ipv6DnsMode::Block);
    assert_eq!(d.reason, "aaaa_blocked");
}

#[test]
fn aaaa_allowed_when_mode_allow() {
    let p = Ipv6DnsPolicy::new(Ipv6DnsMode::Allow);
    let d = evaluate(&p, DnsRecordType::AAAA);
    assert!(d.allowed);
    assert_eq!(d.reason, "aaaa_allowed");
}

#[test]
fn a_not_blocked() {
    let p = Ipv6DnsPolicy::new(Ipv6DnsMode::Block);
    let d = evaluate(&p, DnsRecordType::A);
    assert!(d.allowed);
    assert_eq!(d.reason, "not_aaaa");
}

#[test]
fn other_not_blocked() {
    let p = Ipv6DnsPolicy::new(Ipv6DnsMode::Block);
    let d = evaluate(&p, DnsRecordType::Other);
    assert!(d.allowed);
}

#[test]
fn invalid_mode_rejected() {
    assert!(Ipv6DnsPolicy::parse_mode("bogus").is_err());
    assert_eq!(
        Ipv6DnsPolicy::parse_mode("allow").unwrap(),
        Ipv6DnsMode::Allow
    );
    assert_eq!(
        Ipv6DnsPolicy::parse_mode("BLOCK").unwrap(),
        Ipv6DnsMode::Block
    );
}
