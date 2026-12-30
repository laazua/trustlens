use dns_privacy::{DnsPrivacyConfig, DnsPrivacyError};

#[test]
fn valid_config_passes() {
    let cfg = DnsPrivacyConfig {
        protected_domains: vec!["example.com".into(), "*.internal.example".into()],
    };
    assert!(cfg.validate().is_ok());
}

#[test]
fn empty_protected_domains_rejected() {
    let cfg = DnsPrivacyConfig {
        protected_domains: vec![],
    };
    let err = cfg.validate().unwrap_err();
    match err {
        DnsPrivacyError::InvalidConfig { field, .. } => assert_eq!(field, "protected_domains"),
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn invalid_pattern_rejected() {
    let cfg = DnsPrivacyConfig {
        protected_domains: vec!["http://example.com".into()],
    };
    let err = cfg.validate().unwrap_err();
    match err {
        DnsPrivacyError::InvalidConfig { field, .. } => {
            assert!(field.contains("protected_domains"))
        }
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn duplicate_normalized_patterns_rejected() {
    let cfg = DnsPrivacyConfig {
        protected_domains: vec!["Example.COM.".into(), "example.com".into()],
    };
    let err = cfg.validate().unwrap_err();
    match err {
        DnsPrivacyError::InvalidConfig { field, reason } => {
            assert_eq!(field, "protected_domains");
            assert!(reason.contains("duplicate"));
        }
        other => panic!("unexpected {other:?}"),
    }
}
