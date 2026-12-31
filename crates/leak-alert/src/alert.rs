use crate::model::{AlertReport, AlertSeverity, AlertStatus, LeakAlert, LeakEvent};
use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum AlertError {
    #[error("invalid event")]
    InvalidEvent,
}

fn valid_event(e: &LeakEvent) -> bool {
    let ok = |s: &str| !s.trim().is_empty();
    ok(&e.source) && ok(&e.kind) && ok(&e.detail)
}

pub fn to_alert_report(events: &[LeakEvent]) -> Result<AlertReport, AlertError> {
    if events.iter().any(|e| !valid_event(e)) {
        return Err(AlertError::InvalidEvent);
    }
    let alerts: Vec<LeakAlert> = events
        .iter()
        .filter(|e| e.leaked)
        .map(|e| LeakAlert {
            severity: AlertSeverity::High,
            source: e.source.clone(),
            kind: e.kind.clone(),
            reason: e.detail.clone(),
            action: "block_and_investigate".to_string(),
        })
        .collect();
    let status = if alerts.is_empty() {
        AlertStatus::Ok
    } else {
        AlertStatus::LeakDetected
    };
    Ok(AlertReport { status, alerts })
}
