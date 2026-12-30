use dns_leak_detection::{DnsLeakEvidence, DnsLeakStatus, detect};

#[test]
fn pass_when_controlled_path_and_no_bypass() {
    let report = detect(&DnsLeakEvidence {
        dns_protection_enabled: true,
        protected_query_handled_by_gateway: Some(true),
        bypass_signal_observed: Some(false),
    });
    assert_eq!(report.status, DnsLeakStatus::Pass);
    assert!(!report.checks.is_empty());
    assert!(report.checked_at_unix_ms > 0);
}

#[test]
fn leak_when_bypass_observed() {
    let report = detect(&DnsLeakEvidence {
        dns_protection_enabled: true,
        protected_query_handled_by_gateway: Some(true),
        bypass_signal_observed: Some(true),
    });
    assert_eq!(report.status, DnsLeakStatus::LeakDetected);
    assert!(report.recommendations.iter().any(|r| !r.is_empty()));
}

#[test]
fn leak_when_not_handled_by_gateway() {
    let report = detect(&DnsLeakEvidence {
        dns_protection_enabled: true,
        protected_query_handled_by_gateway: Some(false),
        bypass_signal_observed: Some(false),
    });
    assert_eq!(report.status, DnsLeakStatus::LeakDetected);
}

#[test]
fn unknown_when_evidence_missing() {
    let report = detect(&DnsLeakEvidence {
        dns_protection_enabled: true,
        protected_query_handled_by_gateway: None,
        bypass_signal_observed: None,
    });
    assert_eq!(report.status, DnsLeakStatus::Unknown);
}

#[test]
fn unknown_when_protection_disabled_not_pass() {
    let report = detect(&DnsLeakEvidence {
        dns_protection_enabled: false,
        protected_query_handled_by_gateway: Some(true),
        bypass_signal_observed: Some(false),
    });
    assert_eq!(report.status, DnsLeakStatus::Unknown);
    assert_ne!(report.status, DnsLeakStatus::Pass);
    assert!(report.recommendations.iter().any(|r| r.contains("启用")));
}

#[test]
fn report_is_minimized_no_raw_domain_field() {
    // Report structure has no domain/query field; checks/details are fixed text.
    let report = detect(&DnsLeakEvidence {
        dns_protection_enabled: true,
        protected_query_handled_by_gateway: Some(true),
        bypass_signal_observed: Some(false),
    });
    let json = serde_json::to_string(&report).unwrap();
    assert!(!json.contains("raw_domain"));
    assert!(!json.contains("\"domain\""));
    assert!(!json.contains("\"query\""));
    assert!(json.contains("checks"));
    assert!(json.contains("recommendations"));
}
