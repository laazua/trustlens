use no_content_logs::{ContentLogPolicy, LogField, sanitize};

fn policy() -> ContentLogPolicy {
    ContentLogPolicy {
        allow_content: false,
        allowed_metadata_keys: vec!["event".into(), "outcome".into()],
    }
}

#[test]
fn strips_content_and_unknown_fields() {
    let fields = vec![
        LogField {
            key: "event".into(),
            value: "dns".into(),
            is_content: false,
        },
        LogField {
            key: "outcome".into(),
            value: "ok".into(),
            is_content: false,
        },
        LogField {
            key: "payload".into(),
            value: "secret".into(),
            is_content: true,
        },
        LogField {
            key: "unknown".into(),
            value: "x".into(),
            is_content: false,
        },
    ];
    let out = sanitize(&policy(), &fields).unwrap();
    assert_eq!(
        out.fields,
        vec![
            ("event".into(), "dns".into()),
            ("outcome".into(), "ok".into())
        ]
    );
}

#[test]
fn default_policy_forbids_content_and_allows_empty_allowlist() {
    let p = ContentLogPolicy::default();
    assert!(!p.allow_content);
    let out = sanitize(
        &p,
        &[LogField {
            key: "event".into(),
            value: "x".into(),
            is_content: false,
        }],
    )
    .unwrap();
    assert!(out.fields.is_empty()); // unknown to allowlist
}

#[test]
fn rejects_allow_content_true() {
    let p = ContentLogPolicy {
        allow_content: true,
        allowed_metadata_keys: vec!["event".into()],
    };
    assert!(p.validate().is_err());
    assert!(sanitize(&p, &[]).is_err());
}
