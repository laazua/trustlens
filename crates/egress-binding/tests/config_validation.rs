use egress_binding::{BindingConfigError, EgressBinding, EgressBindingsConfig, EgressKind};

fn http_binding(id: &str, endpoint: &str, enabled: bool) -> EgressBinding {
    EgressBinding {
        id: id.to_string(),
        kind: EgressKind::HttpProxy,
        endpoint: endpoint.to_string(),
        enabled,
    }
}

#[test]
fn valid_single_binding_passes() {
    let cfg = EgressBindingsConfig {
        bindings: vec![http_binding("eg-1", "http://127.0.0.1:8081", true)],
    };
    assert!(cfg.validate().is_ok());
}

#[test]
fn valid_multiple_bindings_pass() {
    let cfg = EgressBindingsConfig {
        bindings: vec![
            http_binding("eg-us", "http://127.0.0.1:8081", true),
            http_binding("eg-backup", "http://127.0.0.1:8082", false),
            http_binding("eg-eu", "http://127.0.0.1:8083", true),
        ],
    };
    assert!(cfg.validate().is_ok());
}

#[test]
fn rejects_empty_id() {
    let cfg = EgressBindingsConfig {
        bindings: vec![http_binding("", "http://127.0.0.1:8081", true)],
    };
    let err = cfg.validate().unwrap_err();
    match err {
        BindingConfigError::InvalidField { field, .. } => assert_eq!(field, "bindings[].id"),
        other => panic!("unexpected error: {other:?}"),
    }
}

#[test]
fn rejects_blank_id() {
    let cfg = EgressBindingsConfig {
        bindings: vec![http_binding("   ", "http://127.0.0.1:8081", true)],
    };
    let err = cfg.validate().unwrap_err();
    match err {
        BindingConfigError::InvalidField { field, .. } => assert_eq!(field, "bindings[].id"),
        other => panic!("unexpected error: {other:?}"),
    }
}

#[test]
fn rejects_empty_endpoint() {
    let cfg = EgressBindingsConfig {
        bindings: vec![http_binding("eg-1", "", true)],
    };
    let err = cfg.validate().unwrap_err();
    match err {
        BindingConfigError::InvalidField { field, .. } => assert_eq!(field, "bindings[].endpoint"),
        other => panic!("unexpected error: {other:?}"),
    }
}

#[test]
fn rejects_invalid_url_endpoint() {
    let cfg = EgressBindingsConfig {
        bindings: vec![http_binding("eg-1", "not-a-url", true)],
    };
    let err = cfg.validate().unwrap_err();
    match err {
        BindingConfigError::InvalidField { field, .. } => assert_eq!(field, "bindings[].endpoint"),
        other => panic!("unexpected error: {other:?}"),
    }
}

#[test]
fn rejects_non_http_scheme() {
    let cfg = EgressBindingsConfig {
        bindings: vec![http_binding("eg-1", "socks5://127.0.0.1:1080", true)],
    };
    let err = cfg.validate().unwrap_err();
    match err {
        BindingConfigError::InvalidField { field, .. } => assert_eq!(field, "bindings[].endpoint"),
        other => panic!("unexpected error: {other:?}"),
    }
}

#[test]
fn rejects_missing_port() {
    let cfg = EgressBindingsConfig {
        bindings: vec![http_binding("eg-1", "http://127.0.0.1", true)],
    };
    let err = cfg.validate().unwrap_err();
    match err {
        BindingConfigError::InvalidField { field, .. } => assert_eq!(field, "bindings[].endpoint"),
        other => panic!("unexpected error: {other:?}"),
    }
}

#[test]
fn rejects_embedded_credentials_without_echoing_secret() {
    let cfg = EgressBindingsConfig {
        bindings: vec![http_binding(
            "eg-1",
            "http://user:pass@127.0.0.1:8081",
            true,
        )],
    };
    let err = cfg.validate().unwrap_err();
    let msg = err.to_string();
    match err {
        BindingConfigError::InvalidField { field, reason } => {
            assert_eq!(field, "bindings[].endpoint");
            assert!(reason.contains("credential") || reason.contains("凭据"));
            assert!(!reason.contains("user:pass"));
            assert!(!reason.contains("pass@"));
        }
        other => panic!("unexpected error: {other:?}"),
    }
    assert!(!msg.contains("user:pass"));
}

#[test]
fn rejects_duplicate_id() {
    let cfg = EgressBindingsConfig {
        bindings: vec![
            http_binding("dup", "http://127.0.0.1:8081", true),
            http_binding("dup", "http://127.0.0.1:8082", true),
        ],
    };
    let err = cfg.validate().unwrap_err();
    match err {
        BindingConfigError::DuplicateId { id } => assert_eq!(id, "dup"),
        other => panic!("unexpected error: {other:?}"),
    }
}
