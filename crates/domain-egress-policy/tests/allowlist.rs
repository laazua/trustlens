use domain_egress_policy::{AllowlistRule, TargetAllowlist};

#[test]
fn exact_and_wildcard_match_allow() {
    let al = TargetAllowlist {
        rules: vec![
            AllowlistRule {
                pattern: "example.com".to_string(),
            },
            AllowlistRule {
                pattern: "*.api.example.com".to_string(),
            },
        ],
    };
    let d = al.check("example.com").unwrap();
    assert!(d.allowed);
    assert_eq!(d.matched_pattern.as_deref(), Some("example.com"));

    let d2 = al.check("v1.api.example.com").unwrap();
    assert!(d2.allowed);
    assert_eq!(d2.matched_pattern.as_deref(), Some("*.api.example.com"));
}

#[test]
fn unmatched_is_denied() {
    let al = TargetAllowlist {
        rules: vec![AllowlistRule {
            pattern: "example.com".to_string(),
        }],
    };
    let d = al.check("evil.com").unwrap();
    assert!(!d.allowed);
    assert!(d.reason.contains("not in allowlist"));
}

#[test]
fn empty_allowlist_denies_all() {
    let al = TargetAllowlist { rules: vec![] };
    let d = al.check("example.com").unwrap();
    assert!(!d.allowed);
}

#[test]
fn normalization_case_and_trailing_dot() {
    let al = TargetAllowlist {
        rules: vec![AllowlistRule {
            pattern: "EXAMPLE.COM.".to_string(),
        }],
    };
    let d = al.check("Example.Com.").unwrap();
    assert!(d.allowed);
}
