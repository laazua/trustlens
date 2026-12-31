use log_lifecycle::{LogRecordMeta, LogRetentionPolicy, is_expired, purge_expired};

fn rec(id: &str, created_at_unix: u64) -> LogRecordMeta {
    LogRecordMeta {
        id: id.into(),
        created_at_unix,
    }
}

#[test]
fn expires_when_age_reaches_retention() {
    let p = LogRetentionPolicy { retention_secs: 60 };
    assert!(!is_expired(&p, 100, 159).unwrap());
    assert!(is_expired(&p, 100, 160).unwrap()); // boundary: exactly retention
    assert!(is_expired(&p, 100, 200).unwrap());
}

#[test]
fn default_policy_is_7_days() {
    let p = LogRetentionPolicy::default();
    assert_eq!(p.retention_secs, 7 * 24 * 60 * 60);
    assert!(!is_expired(&p, 0, 7 * 24 * 60 * 60 - 1).unwrap());
    assert!(is_expired(&p, 0, 7 * 24 * 60 * 60).unwrap());
}

#[test]
fn purge_removes_only_expired() {
    let p = LogRetentionPolicy {
        retention_secs: 100,
    };
    let mut records = vec![rec("old", 0), rec("new", 950), rec("edge", 900)];
    let report = purge_expired(&p, &mut records, 1000).unwrap();
    assert_eq!(report.removed, 2);
    assert_eq!(report.remaining, 1);
    assert_eq!(records, vec![rec("new", 950)]);
}

#[test]
fn purge_noop_when_none_expired() {
    let p = LogRetentionPolicy {
        retention_secs: 100,
    };
    let mut records = vec![rec("a", 950)];
    let report = purge_expired(&p, &mut records, 1000).unwrap();
    assert_eq!(report.removed, 0);
    assert_eq!(report.remaining, 1);
}

#[test]
fn rejects_invalid_retention() {
    let bad = LogRetentionPolicy { retention_secs: 0 };
    assert!(bad.validate().is_err());
    assert!(is_expired(&bad, 0, 0).is_err());
    let mut records = vec![rec("a", 0)];
    assert!(purge_expired(&bad, &mut records, 10).is_err());
    assert_eq!(records.len(), 1); // not partially purged
}
