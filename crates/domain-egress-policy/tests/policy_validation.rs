use domain_egress_policy::{DomainEgressPolicy, DomainEgressRule, DomainPolicyResolver, MatchKind};

fn rule(id: &str, pattern: &str, egress: &str) -> DomainEgressRule {
    DomainEgressRule {
        id: id.to_string(),
        pattern: pattern.to_string(),
        egress_binding_id: egress.to_string(),
    }
}

#[test]
fn rejects_empty_rule_id() {
    let p = DomainEgressPolicy {
        rules: vec![rule("", "a.example.com", "eg1")],
        default_egress_binding_id: None,
    };
    let err = p.validate().unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("rules[].id"));
}

#[test]
fn rejects_empty_pattern() {
    let p = DomainEgressPolicy {
        rules: vec![rule("r1", " ", "eg1")],
        default_egress_binding_id: None,
    };
    let err = p.validate().unwrap_err();
    assert!(err.to_string().contains("rules[].pattern"));
}

#[test]
fn rejects_empty_egress_binding_id() {
    let p = DomainEgressPolicy {
        rules: vec![rule("r1", "a.example.com", "")],
        default_egress_binding_id: None,
    };
    let err = p.validate().unwrap_err();
    assert!(err.to_string().contains("rules[].egress_binding_id"));
}

#[test]
fn rejects_invalid_pattern_with_scheme_or_port() {
    for pat in [
        "https://a.example.com",
        "a.example.com:443",
        "a.example.com/path",
        "*.com",
        "*.",
        "a.*.com",
    ] {
        let p = DomainEgressPolicy {
            rules: vec![rule("r1", pat, "eg1")],
            default_egress_binding_id: None,
        };
        let err = p.validate().unwrap_err();
        assert!(
            err.to_string().contains("rules[].pattern"),
            "pattern {pat} should fail"
        );
    }
}

#[test]
fn rejects_duplicate_normalized_pattern() {
    let p = DomainEgressPolicy {
        rules: vec![
            rule("r1", "Example.COM", "eg1"),
            rule("r2", "example.com", "eg2"),
        ],
        default_egress_binding_id: None,
    };
    let err = p.validate().unwrap_err();
    match err {
        domain_egress_policy::DomainPolicyConfigError::DuplicatePattern { pattern } => {
            assert_eq!(pattern, "example.com");
        }
        other => panic!("unexpected: {other:?}"),
    }
}

#[test]
fn rejects_empty_default_egress_binding_id() {
    let p = DomainEgressPolicy {
        rules: vec![],
        default_egress_binding_id: Some("  ".to_string()),
    };
    let err = p.validate().unwrap_err();
    assert!(err.to_string().contains("default_egress_binding_id"));
}

#[test]
fn valid_policy_passes_and_resolution_is_explainable() {
    let p = DomainEgressPolicy {
        rules: vec![
            rule("r1", "API.Example.com.", "eg-api"),
            rule("r2", "*.example.com", "eg-wild"),
        ],
        default_egress_binding_id: Some("eg-default".to_string()),
    };
    p.validate().unwrap();
    let r = p.resolve("api.example.com").unwrap();
    assert_eq!(r.egress_binding_id, "eg-api");
    assert_eq!(r.matched_rule_id.as_deref(), Some("r1"));
    assert_eq!(r.match_kind, MatchKind::Exact);
    assert_eq!(r.matched_pattern.as_deref(), Some("api.example.com"));

    let r2 = p.resolve("x.example.com").unwrap();
    assert_eq!(r2.matched_rule_id.as_deref(), Some("r2"));
    assert_eq!(r2.match_kind, MatchKind::SuffixWildcard);

    let r3 = p.resolve("other.net").unwrap();
    assert_eq!(r3.egress_binding_id, "eg-default");
    assert_eq!(r3.match_kind, MatchKind::Default);
    assert_eq!(r3.matched_rule_id, None);
}

#[test]
fn rejects_duplicate_rule_id() {
    let p = DomainEgressPolicy {
        rules: vec![
            rule("dup", "a.example.com", "eg1"),
            rule("dup", "b.example.com", "eg2"),
        ],
        default_egress_binding_id: None,
    };
    let err = p.validate().unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("rules[].id"), "unexpected: {msg}");
    assert!(
        msg.contains("dup") || msg.to_lowercase().contains("duplicate"),
        "unexpected: {msg}"
    );
}
