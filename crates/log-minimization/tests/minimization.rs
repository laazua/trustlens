use log_minimization::{LogMinimizationPolicy, MetadataField, minimize};

fn f(key: &str, value: &str) -> MetadataField {
    MetadataField {
        key: key.into(),
        value: value.into(),
    }
}

#[test]
fn keeps_only_allowed_keys() {
    let p = LogMinimizationPolicy {
        allowed_keys: vec!["event".into(), "outcome".into()],
    };
    let out = minimize(
        &p,
        &[
            f("event", "dns"),
            f("outcome", "ok"),
            f("secret", "x"),
            f("unknown", "y"),
        ],
    )
    .unwrap();
    assert_eq!(
        out.fields,
        vec![
            ("event".into(), "dns".into()),
            ("outcome".into(), "ok".into())
        ]
    );
}

#[test]
fn default_empty_allowlist_drops_all() {
    let p = LogMinimizationPolicy::default();
    let out = minimize(&p, &[f("event", "dns")]).unwrap();
    assert!(out.fields.is_empty());
}

#[test]
fn rejects_invalid_config() {
    let empty = LogMinimizationPolicy {
        allowed_keys: vec!["".into()],
    };
    assert!(empty.validate().is_err());
    let dup = LogMinimizationPolicy {
        allowed_keys: vec!["a".into(), "a".into()],
    };
    assert!(dup.validate().is_err());
    assert!(minimize(&dup, &[]).is_err());
}
