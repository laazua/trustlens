use dns_pollution_detection::{DnsPollutionEvidence, DnsPollutionStatus, detect};

#[test]
fn clean_when_baseline_matches() {
    let report = detect(&DnsPollutionEvidence {
        observed_addresses: vec!["1.1.1.1".into(), "2.2.2.2".into()],
        trusted_baseline_addresses: Some(vec!["2.2.2.2".into(), "1.1.1.1".into()]),
        response_received: true,
    });
    assert_eq!(report.status, DnsPollutionStatus::Clean);
    assert!(report.checked_at_unix_ms > 0);
}

#[test]
fn polluted_when_baseline_mismatch() {
    let report = detect(&DnsPollutionEvidence {
        observed_addresses: vec!["6.6.6.6".into()],
        trusted_baseline_addresses: Some(vec!["1.1.1.1".into()]),
        response_received: true,
    });
    assert_eq!(report.status, DnsPollutionStatus::Polluted);
    assert!(!report.recommendations.is_empty());
}

#[test]
fn polluted_when_empty_or_invalid_result() {
    let report = detect(&DnsPollutionEvidence {
        observed_addresses: vec![],
        trusted_baseline_addresses: Some(vec!["1.1.1.1".into()]),
        response_received: true,
    });
    assert_eq!(report.status, DnsPollutionStatus::Polluted);
    let report2 = detect(&DnsPollutionEvidence {
        observed_addresses: vec!["not-an-ip".into()],
        trusted_baseline_addresses: Some(vec!["1.1.1.1".into()]),
        response_received: true,
    });
    assert_eq!(report2.status, DnsPollutionStatus::Polluted);
}

#[test]
fn unknown_when_no_response() {
    let report = detect(&DnsPollutionEvidence {
        observed_addresses: vec!["1.1.1.1".into()],
        trusted_baseline_addresses: Some(vec!["1.1.1.1".into()]),
        response_received: false,
    });
    assert_eq!(report.status, DnsPollutionStatus::Unknown);
    assert_ne!(report.status, DnsPollutionStatus::Clean);
}

#[test]
fn unknown_when_no_baseline() {
    let report = detect(&DnsPollutionEvidence {
        observed_addresses: vec!["1.1.1.1".into()],
        trusted_baseline_addresses: None,
        response_received: true,
    });
    assert_eq!(report.status, DnsPollutionStatus::Unknown);
    assert_ne!(report.status, DnsPollutionStatus::Clean);
}

#[test]
fn report_is_minimized_no_raw_domain_field() {
    let report = detect(&DnsPollutionEvidence {
        observed_addresses: vec!["1.1.1.1".into()],
        trusted_baseline_addresses: Some(vec!["1.1.1.1".into()]),
        response_received: true,
    });
    let json = serde_json::to_string(&report).unwrap();
    assert!(!json.contains("\"domain\""));
    assert!(!json.contains("raw_domain"));
    assert!(json.contains("checks"));
    assert!(json.contains("recommendations"));
}
