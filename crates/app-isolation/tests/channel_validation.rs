use app_isolation::{
    AppIsolationConfig, ApplicationIsolationChannelConfig, validate::validate_config,
};
use domain_egress_policy::{DomainEgressPolicy, DomainEgressRule};
use gateway_entry::EgressBinding;

fn channel(id: &str, listen: &str, egress_id: &str) -> ApplicationIsolationChannelConfig {
    ApplicationIsolationChannelConfig {
        channel_id: id.to_string(),
        listen_addr: listen.to_string(),
        policy: DomainEgressPolicy {
            rules: vec![DomainEgressRule {
                id: format!("r-{id}"),
                pattern: "example.com".to_string(),
                egress_binding_id: egress_id.to_string(),
            }],
            default_egress_binding_id: None,
        },
        egresses: vec![EgressBinding::http_proxy(
            egress_id,
            "http://127.0.0.1:8080",
        )],
        max_connections: 64,
        enabled: true,
    }
}

#[test]
fn empty_channels_is_rejected() {
    let cfg = AppIsolationConfig { channels: vec![] };
    let err = validate_config(&cfg).unwrap_err().to_string();
    assert!(err.contains("channels"));
}

#[test]
fn empty_channel_id_is_rejected() {
    let mut ch = channel("app-a", "127.0.0.1:0", "eg-a");
    ch.channel_id = "   ".to_string();
    let cfg = AppIsolationConfig { channels: vec![ch] };
    let err = validate_config(&cfg).unwrap_err().to_string();
    assert!(err.contains("channel_id"));
}

#[test]
fn duplicate_channel_id_is_rejected() {
    let c1 = channel("app-a", "127.0.0.1:1", "eg-a");
    let mut c2 = channel("app-a", "127.0.0.1:2", "eg-b");
    c2.policy.rules[0].egress_binding_id = "eg-b".to_string();
    let cfg = AppIsolationConfig {
        channels: vec![c1, c2],
    };
    let err = validate_config(&cfg).unwrap_err().to_string();
    assert!(err.contains("duplicate channel id") || err.contains("app-a"));
}

#[test]
fn empty_listen_addr_is_rejected() {
    let mut ch = channel("app-a", "127.0.0.1:0", "eg-a");
    ch.listen_addr = "".to_string();
    let cfg = AppIsolationConfig { channels: vec![ch] };
    let err = validate_config(&cfg).unwrap_err().to_string();
    assert!(err.contains("listen_addr"));
}

#[test]
fn duplicate_listen_addr_is_rejected() {
    let c1 = channel("app-a", "127.0.0.1:8080", "eg-a");
    let mut c2 = channel("app-b", "127.0.0.1:8080", "eg-b");
    c2.policy.rules[0].egress_binding_id = "eg-b".to_string();
    let cfg = AppIsolationConfig {
        channels: vec![c1, c2],
    };
    let err = validate_config(&cfg).unwrap_err().to_string();
    assert!(err.contains("duplicate listen addr") || err.contains("127.0.0.1:8080"));
}

#[test]
fn missing_egress_binding_is_rejected() {
    let mut ch = channel("app-a", "127.0.0.1:0", "eg-a");
    ch.egresses.clear();
    let cfg = AppIsolationConfig { channels: vec![ch] };
    let err = validate_config(&cfg).unwrap_err().to_string();
    assert!(err.contains("egresses") || err.contains("egress"));
}

#[test]
fn invalid_policy_reference_is_rejected() {
    let mut ch = channel("app-a", "127.0.0.1:0", "eg-a");
    ch.policy.rules[0].egress_binding_id = "missing-eg".to_string();
    let cfg = AppIsolationConfig { channels: vec![ch] };
    let err = validate_config(&cfg).unwrap_err().to_string();
    assert!(err.contains("missing-eg") || err.contains("egress") || err.contains("binding"));
}

#[test]
fn disabled_channel_config_is_structurally_valid_but_runtime_rejects() {
    // config validation checks structure; disabled is enforced at runtime (Fail Closed)
    let mut ch = channel("app-a", "127.0.0.1:0", "eg-a");
    ch.enabled = false;
    let cfg = AppIsolationConfig { channels: vec![ch] };
    // structural validation passes
    assert!(validate_config(&cfg).is_ok());
}

#[test]
fn duplicate_listen_addr_conflict_is_rejected_with_field() {
    let c1 = channel("app-a", "127.0.0.1:9000", "eg-a");
    let mut c2 = channel("app-b", "127.0.0.1:9000", "eg-b");
    c2.policy.rules[0].egress_binding_id = "eg-b".to_string();
    let cfg = AppIsolationConfig {
        channels: vec![c1, c2],
    };
    let err = validate_config(&cfg).unwrap_err().to_string();
    assert!(err.contains("127.0.0.1:9000"));
}
