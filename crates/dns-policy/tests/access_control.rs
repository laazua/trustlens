use dns_policy::{
    DomainAccessAction, DomainAccessDecision, DomainAccessPolicy, DomainAccessRule, evaluate_access,
};

fn cfg(rules: Vec<DomainAccessRule>) -> DomainAccessPolicy {
    DomainAccessPolicy {
        default_action: DomainAccessAction::Deny,
        rules,
    }
}

#[test]
fn allow_deny_and_default_deny() {
    let config = cfg(vec![
        DomainAccessRule {
            domain: "a.test".into(),
            action: DomainAccessAction::Allow,
        },
        DomainAccessRule {
            domain: "b.test".into(),
            action: DomainAccessAction::Deny,
        },
    ]);
    let a = evaluate_access(&config, "A.TEST.").unwrap();
    assert!(a.matched);
    assert_eq!(a.action, DomainAccessAction::Allow);
    assert_eq!(a.reason, "matched_allow");
    assert_eq!(a.domain, "a.test");

    let b = evaluate_access(&config, "b.test").unwrap();
    assert_eq!(b.action, DomainAccessAction::Deny);
    assert_eq!(b.reason, "matched_deny");

    let c = evaluate_access(&config, "c.test").unwrap();
    assert!(!c.matched);
    assert_eq!(c.action, DomainAccessAction::Deny);
    assert_eq!(c.reason, "default_deny");
}

#[test]
fn conflict_and_invalid_domain_rejected() {
    let conflict = cfg(vec![
        DomainAccessRule {
            domain: "a.test".into(),
            action: DomainAccessAction::Allow,
        },
        DomainAccessRule {
            domain: "A.TEST".into(),
            action: DomainAccessAction::Deny,
        },
    ]);
    assert!(conflict.validate().is_err());

    let invalid = cfg(vec![DomainAccessRule {
        domain: " ".into(),
        action: DomainAccessAction::Allow,
    }]);
    assert!(invalid.validate().is_err());
}

#[test]
fn reason_codes_minimal() {
    let allow_default = DomainAccessPolicy {
        default_action: DomainAccessAction::Allow,
        rules: vec![],
    };
    let d = evaluate_access(&allow_default, "x.test").unwrap();
    assert_eq!(d.reason, "default_allow");
    assert_eq!(d.action, DomainAccessAction::Allow);
}
