use crate::model::{KillSwitchAction, KillSwitchDecision, KillSwitchPolicy};
use leak_alert::{AlertReport, AlertStatus};

pub fn decide(policy: &KillSwitchPolicy, report: &AlertReport) -> KillSwitchDecision {
    if !policy.enabled {
        return KillSwitchDecision {
            action: KillSwitchAction::Block,
            reason: "kill_switch_disabled_policy_unsafe".into(),
        };
    }
    match report.status {
        AlertStatus::Ok => KillSwitchDecision {
            action: KillSwitchAction::Allow,
            reason: "no_leak_detected".into(),
        },
        AlertStatus::LeakDetected => KillSwitchDecision {
            action: KillSwitchAction::Block,
            reason: "leak_detected".into(),
        },
        AlertStatus::Invalid => KillSwitchDecision {
            action: KillSwitchAction::Block,
            reason: "invalid_alert_report".into(),
        },
    }
}
