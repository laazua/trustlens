use egress_binding::{
    BindingResolver, BindingSelectionError, EgressBinding, EgressBindingsConfig, EgressKind,
};

fn http_binding(id: &str, endpoint: &str, enabled: bool) -> EgressBinding {
    EgressBinding {
        id: id.to_string(),
        kind: EgressKind::HttpProxy,
        endpoint: endpoint.to_string(),
        enabled,
    }
}

fn sample_config() -> EgressBindingsConfig {
    EgressBindingsConfig {
        bindings: vec![
            http_binding("eg-us", "http://127.0.0.1:8081", true),
            http_binding("eg-backup", "http://127.0.0.1:8082", false),
            http_binding("eg-eu", "http://127.0.0.1:8083", true),
        ],
    }
}

#[test]
fn resolves_enabled_binding_by_id() {
    let cfg = sample_config();
    let selected = cfg.resolve("eg-us").unwrap();
    assert_eq!(selected.id, "eg-us");
    assert_eq!(selected.endpoint, "http://127.0.0.1:8081");
    assert!(selected.enabled);
}

#[test]
fn missing_id_returns_not_found() {
    let cfg = sample_config();
    let err = cfg.resolve("missing").unwrap_err();
    match err {
        BindingSelectionError::NotFound { id } => assert_eq!(id, "missing"),
        other => panic!("unexpected error: {other:?}"),
    }
}

#[test]
fn disabled_binding_returns_disabled_not_fallback() {
    let cfg = sample_config();
    let err = cfg.resolve("eg-backup").unwrap_err();
    match err {
        BindingSelectionError::Disabled { id } => assert_eq!(id, "eg-backup"),
        other => panic!("unexpected error: {other:?}"),
    }
}

#[test]
fn multiple_bindings_are_enumerated_without_loss() {
    let cfg = sample_config();
    let all = cfg.bindings();
    assert_eq!(all.len(), 3);
    assert_eq!(all[0].id, "eg-us");
    assert_eq!(all[0].kind, EgressKind::HttpProxy);
    assert_eq!(all[0].endpoint, "http://127.0.0.1:8081");
    assert!(all[0].enabled);

    assert_eq!(all[1].id, "eg-backup");
    assert_eq!(all[1].endpoint, "http://127.0.0.1:8082");
    assert!(!all[1].enabled);

    assert_eq!(all[2].id, "eg-eu");
    assert_eq!(all[2].endpoint, "http://127.0.0.1:8083");
    assert!(all[2].enabled);
}
