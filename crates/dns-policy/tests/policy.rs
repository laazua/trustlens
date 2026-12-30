use dns_policy::{DnsPolicyAction, DnsPolicyConfig, DnsPolicyRule, decide};

fn cfg(rules: Vec<DnsPolicyRule>) -> DnsPolicyConfig {
    DnsPolicyConfig {
        default_action: DnsPolicyAction::Block,
        rules,
    }
}

#[test]
fn allow_and_block_and_default_fail_closed() {
    let config = cfg(vec![
        DnsPolicyRule {
            domain: "a.test".into(),
            action: DnsPolicyAction::Allow,
            custom_addresses: vec![],
        },
        DnsPolicyRule {
            domain: "b.test".into(),
            action: DnsPolicyAction::Block,
            custom_addresses: vec![],
        },
    ]);
    let a = decide(&config, "A.TEST.").unwrap();
    assert!(a.matched);
    assert_eq!(a.action, DnsPolicyAction::Allow);
    assert_eq!(a.reason, "matched_allow");

    let b = decide(&config, "b.test").unwrap();
    assert_eq!(b.action, DnsPolicyAction::Block);

    let c = decide(&config, "c.test").unwrap();
    assert!(!c.matched);
    assert_eq!(c.action, DnsPolicyAction::Block);
    assert_eq!(c.reason, "default_block");
}

#[test]
fn custom_returns_fixed_addresses() {
    let config = cfg(vec![DnsPolicyRule {
        domain: "x.test".into(),
        action: DnsPolicyAction::Custom,
        custom_addresses: vec!["1.2.3.4".into(), "::1".into()],
    }]);
    let d = decide(&config, "x.test").unwrap();
    assert_eq!(d.action, DnsPolicyAction::Custom);
    assert_eq!(d.custom_addresses.len(), 2);
    assert_eq!(d.reason, "matched_custom");
}

#[test]
fn invalid_custom_rejected() {
    let config = cfg(vec![DnsPolicyRule {
        domain: "x.test".into(),
        action: DnsPolicyAction::Custom,
        custom_addresses: vec!["not-ip".into()],
    }]);
    assert!(config.validate().is_err());
    assert!(decide(&config, "x.test").is_err());
}

#[test]
fn conflict_and_invalid_domain_rejected() {
    let conflict = cfg(vec![
        DnsPolicyRule {
            domain: "a.test".into(),
            action: DnsPolicyAction::Allow,
            custom_addresses: vec![],
        },
        DnsPolicyRule {
            domain: "A.TEST".into(),
            action: DnsPolicyAction::Block,
            custom_addresses: vec![],
        },
    ]);
    assert!(conflict.validate().is_err());

    let invalid = cfg(vec![DnsPolicyRule {
        domain: " ".into(),
        action: DnsPolicyAction::Allow,
        custom_addresses: vec![],
    }]);
    assert!(invalid.validate().is_err());
}

#[test]
fn unexpected_custom_addresses_rejected() {
    let config = cfg(vec![DnsPolicyRule {
        domain: "a.test".into(),
        action: DnsPolicyAction::Allow,
        custom_addresses: vec!["1.1.1.1".into()],
    }]);
    assert!(config.validate().is_err());
}
