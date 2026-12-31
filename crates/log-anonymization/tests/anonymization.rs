use log_anonymization::{AnonymizationPolicy, LogField, anonymize};

fn p(scope: &[u8], fields: &[&str]) -> AnonymizationPolicy {
    AnonymizationPolicy {
        scope_key: scope.to_vec(),
        fields: fields.iter().map(|s| s.to_string()).collect(),
    }
}
fn f(key: &str, value: &str) -> LogField {
    LogField {
        key: key.into(),
        value: value.into(),
    }
}

#[test]
fn anonymizes_configured_fields_only() {
    let policy = p(b"scope-a", &["user_id", "ip"]);
    let out = anonymize(
        &policy,
        &[
            f("user_id", "alice"),
            f("ip", "1.2.3.4"),
            f("event", "login"),
        ],
    )
    .unwrap();
    assert_eq!(out.fields.len(), 3);
    assert_eq!(out.fields[0].0, "user_id");
    assert_ne!(out.fields[0].1, "alice");
    assert!(!out.fields[0].1.is_empty());
    assert_eq!(out.fields[1].0, "ip");
    assert_ne!(out.fields[1].1, "1.2.3.4");
    assert_eq!(out.fields[2], ("event".into(), "login".into())); // untouched
}

#[test]
fn same_scope_same_input_is_consistent() {
    let policy = p(b"scope-a", &["user_id"]);
    let a = anonymize(&policy, &[f("user_id", "alice")]).unwrap();
    let b = anonymize(&policy, &[f("user_id", "alice")]).unwrap();
    assert_eq!(a, b);
}

#[test]
fn different_input_or_scope_differs() {
    let p1 = p(b"scope-a", &["user_id"]);
    let p2 = p(b"scope-b", &["user_id"]);
    let a = anonymize(&p1, &[f("user_id", "alice")]).unwrap();
    let b = anonymize(&p1, &[f("user_id", "bob")]).unwrap();
    let c = anonymize(&p2, &[f("user_id", "alice")]).unwrap();
    assert_ne!(a.fields[0].1, b.fields[0].1);
    assert_ne!(a.fields[0].1, c.fields[0].1);
}

#[test]
fn rejects_invalid_policy() {
    let empty_key = p(b"", &["user_id"]);
    assert!(empty_key.validate().is_err());
    assert!(anonymize(&empty_key, &[f("user_id", "alice")]).is_err());

    let empty_field = p(b"k", &[""]);
    assert!(empty_field.validate().is_err());

    let dup = p(b"k", &["user_id", "user_id"]);
    assert!(dup.validate().is_err());
    assert!(anonymize(&dup, &[f("user_id", "alice")]).is_err());
}

#[test]
fn debug_does_not_leak_scope_key() {
    let policy = p(b"super-secret", &["user_id"]);
    let dbg = format!("{:?}", policy);
    assert!(!dbg.contains("super-secret"));
    assert!(!dbg.contains("115")); // 's' byte, avoid accidental leak
    assert!(dbg.contains("scope_key"));
    assert!(dbg.contains("[REDACTED]"));
}
