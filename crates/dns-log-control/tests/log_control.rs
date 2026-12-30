use dns_log_control::{DnsLogEvent, DnsLogMode, DnsLogPolicy};

fn event() -> DnsLogEvent {
    DnsLogEvent {
        event_kind: "dns_resolve".into(),
        outcome: "error".into(),
        domain: Some("secret.example.com".into()),
        addresses: vec!["1.2.3.4".into()],
        reason_code: Some("upstream_timeout".into()),
    }
}

#[test]
fn off_returns_no_record() {
    let p = DnsLogPolicy::new(DnsLogMode::Off);
    assert!(p.sanitize(&event()).is_none());
}

#[test]
fn minimal_returns_sanitized_record() {
    let p = DnsLogPolicy::default();
    let r = p.sanitize(&event()).unwrap();
    assert_eq!(r.event_kind, "dns_resolve");
    assert_eq!(r.outcome, "error");
    assert_eq!(r.reason_code.as_deref(), Some("upstream_timeout"));
    let json = serde_json::to_string(&r).unwrap();
    assert!(!json.contains("secret.example.com"));
    assert!(!json.contains("1.2.3.4"));
    assert!(!json.contains("domain"));
    assert!(!json.contains("addresses"));
}

#[test]
fn invalid_mode_rejected() {
    assert!(DnsLogPolicy::parse_mode("full").is_err());
    assert!(DnsLogPolicy::parse_mode("off").is_ok());
    assert!(DnsLogPolicy::parse_mode("minimal").is_ok());
}
