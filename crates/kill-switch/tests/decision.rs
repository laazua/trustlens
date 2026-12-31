use kill_switch::{KillSwitchAction, KillSwitchPolicy, decide};
use leak_alert::{AlertReport, AlertSeverity, AlertStatus, LeakAlert};

fn report(status: AlertStatus, alerts: Vec<LeakAlert>) -> AlertReport {
    AlertReport { status, alerts }
}

fn leak_alert() -> LeakAlert {
    LeakAlert {
        severity: AlertSeverity::High,
        source: "dns".into(),
        kind: "dns_leak".into(),
        reason: "leak".into(),
        action: "block".into(),
    }
}

#[test]
fn leak_report_triggers_block() {
    let d = decide(
        &KillSwitchPolicy::default(),
        &report(AlertStatus::LeakDetected, vec![leak_alert()]),
    );
    assert_eq!(d.action, KillSwitchAction::Block);
    assert!(!d.reason.trim().is_empty());
}

#[test]
fn ok_report_allows() {
    let d = decide(
        &KillSwitchPolicy::default(),
        &report(AlertStatus::Ok, vec![]),
    );
    assert_eq!(d.action, KillSwitchAction::Allow);
}

#[test]
fn invalid_report_triggers_block_fail_closed() {
    let d = decide(
        &KillSwitchPolicy::default(),
        &report(AlertStatus::Invalid, vec![]),
    );
    assert_eq!(d.action, KillSwitchAction::Block);
}

#[test]
fn default_policy_is_enabled() {
    let p = KillSwitchPolicy::default();
    assert!(p.enabled);
}
