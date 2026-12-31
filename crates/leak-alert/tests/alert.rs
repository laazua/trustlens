use dns_leak_detection::{DnsLeakEvidence, DnsLeakStatus, detect};
use leak_alert::{AlertError, AlertSeverity, AlertStatus, LeakEvent, to_alert_report};

fn ev(source: &str, kind: &str, leaked: bool, detail: &str) -> LeakEvent {
    LeakEvent {
        source: source.into(),
        kind: kind.into(),
        leaked,
        detail: detail.into(),
    }
}

#[test]
fn leaked_event_produces_alert() {
    let report = to_alert_report(&[ev(
        "dns-leak-detection",
        "dns_leak",
        true,
        "resolver mismatch",
    )])
    .unwrap();
    assert_eq!(report.status, AlertStatus::LeakDetected);
    assert_eq!(report.alerts.len(), 1);
    let a = &report.alerts[0];
    assert_eq!(a.severity, AlertSeverity::High);
    assert_eq!(a.source, "dns-leak-detection");
    assert_eq!(a.kind, "dns_leak");
    assert_eq!(a.reason, "resolver mismatch");
    assert!(!a.action.is_empty());
}

#[test]
fn clean_event_returns_ok() {
    let report =
        to_alert_report(&[ev("dns-leak-detection", "dns_leak", false, "no leak")]).unwrap();
    assert_eq!(report.status, AlertStatus::Ok);
    assert!(report.alerts.is_empty());
}

#[test]
fn multiple_events_not_lost() {
    let report = to_alert_report(&[
        ev("dns-leak-detection", "dns_leak", true, "leak a"),
        ev("dns-leak-detection", "dns_leak", false, "ok b"),
        ev("dns-leak-detection", "dns_leak", true, "leak c"),
    ])
    .unwrap();
    assert_eq!(report.status, AlertStatus::LeakDetected);
    assert_eq!(report.alerts.len(), 2);
    assert_eq!(report.alerts[0].reason, "leak a");
    assert_eq!(report.alerts[1].reason, "leak c");
}

#[test]
fn integrates_dns_leak_detection_result() {
    let evidence = DnsLeakEvidence {
        dns_protection_enabled: true,
        protected_query_handled_by_gateway: Some(false),
        bypass_signal_observed: Some(true),
    };
    let det = detect(&evidence);
    let event = LeakEvent {
        source: "dns-leak-detection".into(),
        kind: "dns_leak".into(),
        leaked: det.status == DnsLeakStatus::LeakDetected,
        detail: format!("{:?}", det.status),
    };
    let report = to_alert_report(&[event]).unwrap();
    assert_eq!(report.status, AlertStatus::LeakDetected);
    assert_eq!(report.alerts[0].kind, "dns_leak");
}

#[test]
fn rejects_invalid_event() {
    assert_eq!(
        to_alert_report(&[ev("", "dns_leak", true, "x")]).unwrap_err(),
        AlertError::InvalidEvent
    );
    assert_eq!(
        to_alert_report(&[ev("src", "", true, "x")]).unwrap_err(),
        AlertError::InvalidEvent
    );
    assert_eq!(
        to_alert_report(&[ev("src", "dns_leak", true, " ")]).unwrap_err(),
        AlertError::InvalidEvent
    );
}
