mod common;

use common::{FakeEgress, MockHttpTarget, send_http_proxy_get};
use gateway_entry::GatewayEntry;
use gateway_entry::config::{ConfigError, GatewayConfig};
use std::collections::HashMap;
use std::io::Write;

fn write_temp(name: &str, content: &str) -> std::path::PathBuf {
    let mut p = std::env::temp_dir();
    p.push(format!(
        "trustlens_{}_{}_{}",
        name,
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&p).unwrap();
    let file = p.join("config.toml");
    let mut f = std::fs::File::create(&file).unwrap();
    f.write_all(content.as_bytes()).unwrap();
    file
}

fn minimal_toml() -> &'static str {
    r#"
listen_addr = "127.0.0.1:8080"

[[egresses]]
id = "egress-1"
kind = "http_proxy"
endpoint = "http://127.0.0.1:3128"
enabled = true

[policy]
default_egress_binding_id = "egress-1"
"#
}

#[test]
fn loads_minimal_valid_config() {
    let path = write_temp("ok", minimal_toml());
    let cfg = GatewayConfig::load(&path).unwrap();
    assert_eq!(cfg.listen_addr, "127.0.0.1:8080");
    assert_eq!(cfg.egresses.len(), 1);
    assert_eq!(cfg.egresses[0].id, "egress-1");
    assert_eq!(
        cfg.policy.default_egress_binding_id.as_deref(),
        Some("egress-1")
    );
}

#[test]
fn rejects_missing_listen_addr() {
    let path = write_temp(
        "missing",
        r#"
[[egresses]]
id = "egress-1"
kind = "http_proxy"
endpoint = "http://127.0.0.1:3128"

[policy]
default_egress_binding_id = "egress-1"
"#,
    );
    let err = GatewayConfig::load(&path).unwrap_err();
    match err {
        ConfigError::Parse { .. } | ConfigError::Invalid { .. } => {}
        other => panic!("unexpected: {other:?}"),
    }
}

#[test]
fn rejects_empty_egresses() {
    let path = write_temp(
        "empty",
        r#"
listen_addr = "127.0.0.1:8080"
egresses = []

[policy]
default_egress_binding_id = "egress-1"
"#,
    );
    let err = GatewayConfig::load(&path).unwrap_err();
    match err {
        ConfigError::Invalid { field, .. } => assert_eq!(field, "egresses"),
        other => panic!("unexpected: {other:?}"),
    }
}

#[test]
fn rejects_invalid_kind() {
    let path = write_temp(
        "kind",
        r#"
listen_addr = "127.0.0.1:8080"

[[egresses]]
id = "egress-1"
kind = "socks5"
endpoint = "http://127.0.0.1:3128"

[policy]
default_egress_binding_id = "egress-1"
"#,
    );
    let err = GatewayConfig::load(&path).unwrap_err();
    match err {
        ConfigError::Invalid { field, .. } => assert!(field.contains("kind")),
        other => panic!("unexpected: {other:?}"),
    }
}

#[test]
fn rejects_missing_file() {
    let err = GatewayConfig::load("/no/such/config.toml").unwrap_err();
    match err {
        ConfigError::Read { .. } => {}
        other => panic!("unexpected: {other:?}"),
    }
}

#[test]
fn builds_runtime_config() {
    let path = write_temp("runtime", minimal_toml());
    let cfg = GatewayConfig::load(&path).unwrap();
    let (routed, connectors) = cfg.into_runtime().unwrap();
    assert_eq!(routed.listen_addr, "127.0.0.1:8080");
    assert_eq!(routed.egresses.len(), 1);
    assert!(connectors.contains_key("egress-1"));
    assert_eq!(
        routed.policy.default_egress_binding_id.as_deref(),
        Some("egress-1")
    );
}

use std::process::Command;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_gateway-entry"))
}

#[test]
fn cli_help_shows_usage() {
    let out = bin().arg("--help").output().unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("USAGE"));
    assert!(stdout.contains("run --config"));
}

#[test]
fn cli_run_missing_config_arg_fails() {
    let out = bin().args(["run"]).output().unwrap();
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("--config"));
}

#[test]
fn cli_run_missing_file_fails() {
    let out = bin()
        .args(["run", "--config", "/no/such/config.toml"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("config error"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn config_runtime_can_start_and_proxy_request() {
    let target = MockHttpTarget::start("hello-config");
    let toml = r#"
listen_addr = "127.0.0.1:0"

[[egresses]]
id = "egress-1"
kind = "http_proxy"
endpoint = "http://127.0.0.1:3128"
enabled = true

[policy]
default_egress_binding_id = "egress-1"
"#;
    let path = write_temp("e2e", toml);
    let cfg = GatewayConfig::load(&path).unwrap();
    let (routed, _connectors) = cfg.into_runtime().unwrap();

    // 使用本地 mock egress 替换实际 connector，验证配置构建出的运行时可启动并转发
    let egress = FakeEgress::ok_to("egress-1", target.addr());
    let connectors = HashMap::from([("egress-1".to_string(), egress)]);
    let mut entry = GatewayEntry::new(routed, connectors).unwrap();
    entry.start().await.unwrap();

    let out = send_http_proxy_get(&entry.status().listen_addr, "example.com", "/");
    assert!(out.contains("200 OK"));
    assert!(out.contains("hello-config"));

    entry.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn config_allowlist_allows_match_and_rejects_miss() {
    let target = MockHttpTarget::start("ok-allow");
    let toml = format!(
        r#"
listen_addr = "127.0.0.1:0"

[[egresses]]
id = "egress-1"
kind = "http_proxy"
endpoint = "http://127.0.0.1:3128"
enabled = true

[policy]
default_egress_binding_id = "egress-1"

[allowlist]
rules = [{{ pattern = "allowed.example.com" }}]
"#
    );
    let path = write_temp("allow", &toml);
    let cfg = GatewayConfig::load(&path).unwrap();
    let (routed, _) = cfg.into_runtime().unwrap();
    let egress = FakeEgress::ok_to("egress-1", target.addr());
    let calls = egress.calls.clone();
    let mut entry =
        GatewayEntry::new(routed, HashMap::from([("egress-1".to_string(), egress)])).unwrap();
    entry.start().await.unwrap();

    let ok = send_http_proxy_get(&entry.status().listen_addr, "allowed.example.com", "/");
    assert!(ok.contains("200 OK"));
    let blocked = send_http_proxy_get(&entry.status().listen_addr, "blocked.example.com", "/");
    assert!(blocked.contains("403"));
    assert_eq!(calls.lock().unwrap().len(), 1);

    entry.stop().await.unwrap();
}

#[test]
fn config_allowlist_invalid_empty_rules_rejected() {
    let toml = r#"
listen_addr = "127.0.0.1:0"

[[egresses]]
id = "egress-1"
kind = "http_proxy"
endpoint = "http://127.0.0.1:3128"

[policy]
default_egress_binding_id = "egress-1"

[allowlist]
rules = []
"#;
    let path = write_temp("allowbad", toml);
    let err = GatewayConfig::load(&path).unwrap_err();
    match err {
        ConfigError::Invalid { field, .. } => assert!(field.contains("allowlist")),
        other => panic!("{other:?}"),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn config_failover_and_rotation_selects_by_rotation() {
    let target = MockHttpTarget::start("ok-rr");
    let toml = r#"
listen_addr = "127.0.0.1:0"
candidate_selector = "rotation"

[[egresses]]
id = "primary"
kind = "http_proxy"
endpoint = "http://127.0.0.1:3128"
enabled = true

[[egresses]]
id = "secondary"
kind = "http_proxy"
endpoint = "http://127.0.0.1:3129"
enabled = true

[policy]
default_egress_binding_id = "primary"

[failover]
try_unknown = true

[failover.candidates_by_primary]
primary = ["secondary"]
"#;
    let path = write_temp("rr", toml);
    let cfg = GatewayConfig::load(&path).unwrap();
    let (routed, _) = cfg.into_runtime().unwrap();
    let primary = FakeEgress::ok_to("primary", target.addr());
    let secondary = FakeEgress::ok_to("secondary", target.addr());
    let p_calls = primary.calls.clone();
    let s_calls = secondary.calls.clone();
    let mut entry = GatewayEntry::new(
        routed,
        HashMap::from([
            ("primary".to_string(), primary),
            ("secondary".to_string(), secondary),
        ]),
    )
    .unwrap();
    entry.start().await.unwrap();

    let out1 = send_http_proxy_get(&entry.status().listen_addr, "example.com", "/");
    let out2 = send_http_proxy_get(&entry.status().listen_addr, "example.com", "/");
    assert!(out1.contains("200 OK"));
    assert!(out2.contains("200 OK"));
    assert_eq!(p_calls.lock().unwrap().len(), 1);
    assert_eq!(s_calls.lock().unwrap().len(), 1);

    entry.stop().await.unwrap();
}

#[test]
fn config_rejects_unknown_candidate_selector() {
    let toml = r#"
listen_addr = "127.0.0.1:0"
candidate_selector = "random"

[[egresses]]
id = "egress-1"
kind = "http_proxy"
endpoint = "http://127.0.0.1:3128"

[policy]
default_egress_binding_id = "egress-1"
"#;
    let path = write_temp("badsel", toml);
    let err = GatewayConfig::load(&path).unwrap_err();
    match err {
        ConfigError::Invalid { field, .. } => assert_eq!(field, "candidate_selector"),
        other => panic!("{other:?}"),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn config_geo_filter_allows_match_and_rejects_no_match() {
    let target = MockHttpTarget::start("ok-geo");
    let toml = r#"
listen_addr = "127.0.0.1:0"

[[egresses]]
id = "us-egress"
kind = "http_proxy"
endpoint = "http://127.0.0.1:3128"
enabled = true

[[egresses]]
id = "jp-egress"
kind = "http_proxy"
endpoint = "http://127.0.0.1:3129"
enabled = true

[policy]
default_egress_binding_id = "us-egress"

[failover.candidates_by_primary]
us-egress = ["jp-egress"]

[geo_filter.rule]
country_code = "US"

[[geo_filter.nodes]]
id = "us-egress"
country_code = "US"

[[geo_filter.nodes]]
id = "jp-egress"
country_code = "JP"
"#;
    let path = write_temp("geo", toml);
    let cfg = GatewayConfig::load(&path).unwrap();
    let (routed, _) = cfg.into_runtime().unwrap();
    let us = FakeEgress::ok_to("us-egress", target.addr());
    let jp = FakeEgress::ok_to("jp-egress", target.addr());
    let us_calls = us.calls.clone();
    let jp_calls = jp.calls.clone();
    let mut entry = GatewayEntry::new(
        routed,
        HashMap::from([("us-egress".to_string(), us), ("jp-egress".to_string(), jp)]),
    )
    .unwrap();
    entry.start().await.unwrap();

    let out = send_http_proxy_get(&entry.status().listen_addr, "example.com", "/");
    assert!(out.contains("200 OK"));
    assert_eq!(us_calls.lock().unwrap().len(), 1);
    assert!(jp_calls.lock().unwrap().is_empty());
    entry.stop().await.unwrap();
}

#[test]
fn config_geo_filter_rejects_unknown_node_id() {
    let toml = r#"
listen_addr = "127.0.0.1:0"

[[egresses]]
id = "us-egress"
kind = "http_proxy"
endpoint = "http://127.0.0.1:3128"

[policy]
default_egress_binding_id = "us-egress"

[geo_filter.rule]
country_code = "US"

[[geo_filter.nodes]]
id = "missing"
country_code = "US"
"#;
    let path = write_temp("geobad", toml);
    let err = GatewayConfig::load(&path).unwrap_err();
    match err {
        ConfigError::Invalid { field, .. } => assert!(field.contains("geo_filter.nodes")),
        other => panic!("{other:?}"),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn config_geo_filter_no_match_fails_closed() {
    let target = MockHttpTarget::start("should-not-pass");
    let toml = r#"
listen_addr = "127.0.0.1:0"

[[egresses]]
id = "us-egress"
kind = "http_proxy"
endpoint = "http://127.0.0.1:3128"
enabled = true

[policy]
default_egress_binding_id = "us-egress"

[geo_filter.rule]
country_code = "DE"

[[geo_filter.nodes]]
id = "us-egress"
country_code = "US"
"#;
    let path = write_temp("geonomatch", toml);
    let cfg = GatewayConfig::load(&path).unwrap();
    let (routed, _) = cfg.into_runtime().unwrap();
    let us = FakeEgress::ok_to("us-egress", target.addr());
    let us_calls = us.calls.clone();
    let mut entry =
        GatewayEntry::new(routed, HashMap::from([("us-egress".to_string(), us)])).unwrap();
    entry.start().await.unwrap();

    let out = send_http_proxy_get(&entry.status().listen_addr, "example.com", "/");
    assert!(out.contains("502"));
    assert!(us_calls.lock().unwrap().is_empty());
    entry.stop().await.unwrap();
}

#[test]
fn loads_valid_health_check_config_and_wires_runtime() {
    let toml = format!(
        r#"{}
[health_check]
interval_ms = 250
timeout_ms = 100
egress_ids = ["egress-1"]
"#,
        minimal_toml()
    );
    let path = write_temp("health-ok", &toml);
    let cfg = GatewayConfig::load(&path).unwrap();
    let hc = cfg.health_check.as_ref().expect("health_check parsed");
    assert_eq!(hc.interval_ms, 250);
    assert_eq!(hc.timeout_ms, 100);
    assert_eq!(hc.egress_ids, vec!["egress-1".to_string()]);

    let (routed, _) = cfg.into_runtime().unwrap();
    assert!(routed.health_view.is_some());
    let schedule = routed.health_schedule.expect("schedule set");
    assert_eq!(schedule.interval, std::time::Duration::from_millis(250));
    assert_eq!(schedule.egress_ids, vec!["egress-1".to_string()]);
}

#[test]
fn default_config_disables_health_check() {
    let path = write_temp("health-default", minimal_toml());
    let cfg = GatewayConfig::load(&path).unwrap();
    assert!(cfg.health_check.is_none());
    let (routed, _) = cfg.into_runtime().unwrap();
    assert!(routed.health_view.is_none());
    assert!(routed.health_schedule.is_none());
}

#[test]
fn rejects_invalid_health_check_configs() {
    let cases = [
        (
            "interval",
            "interval_ms = 0\ntimeout_ms = 100\negress_ids = [\"egress-1\"]",
            "health_check.interval_ms",
        ),
        (
            "timeout",
            "interval_ms = 100\ntimeout_ms = 0\negress_ids = [\"egress-1\"]",
            "health_check.timeout_ms",
        ),
        (
            "empty",
            "interval_ms = 100\ntimeout_ms = 100\negress_ids = []",
            "health_check.egress_ids",
        ),
        (
            "unknown",
            "interval_ms = 100\ntimeout_ms = 100\negress_ids = [\"missing\"]",
            "health_check.egress_ids",
        ),
        (
            "duplicate",
            "interval_ms = 100\ntimeout_ms = 100\negress_ids = [\"egress-1\", \"egress-1\"]",
            "health_check.egress_ids",
        ),
        (
            "blank",
            "interval_ms = 100\ntimeout_ms = 100\negress_ids = [\"  \"]",
            "health_check.egress_ids",
        ),
    ];
    for (name, section, expected_field) in cases {
        let toml = format!("{}\n[health_check]\n{}\n", minimal_toml(), section);
        let path = write_temp(&format!("health-bad-{name}"), &toml);
        let err = GatewayConfig::load(&path).unwrap_err();
        match err {
            ConfigError::Invalid { field, .. } => assert_eq!(field, expected_field, "case {name}"),
            other => panic!("case {name}: unexpected {other:?}"),
        }
    }
}

#[test]
fn loads_valid_dns_privacy_config() {
    let toml = format!(
        r#"{}

[dns_privacy]
protected_domains = ["example.com", "*.internal.example"]
"#,
        minimal_toml()
    );
    let path = write_temp("dns-ok", &toml);
    let cfg = GatewayConfig::load(&path).unwrap();
    let dns = cfg.dns_privacy.as_ref().expect("dns_privacy parsed");
    assert_eq!(
        dns.protected_domains,
        vec!["example.com".to_string(), "*.internal.example".to_string()]
    );
}

#[test]
fn default_config_has_no_dns_privacy() {
    let path = write_temp("dns-default", minimal_toml());
    let cfg = GatewayConfig::load(&path).unwrap();
    assert!(cfg.dns_privacy.is_none());
}

#[test]
fn rejects_invalid_dns_privacy_configs() {
    let cases = [
        (
            "empty",
            "protected_domains = []",
            "dns_privacy.protected_domains",
        ),
        (
            "bad-pattern",
            "protected_domains = [\"http://example.com\"]",
            "dns_privacy.protected_domains",
        ),
        (
            "duplicate",
            "protected_domains = [\"Example.COM.\", \"example.com\"]",
            "dns_privacy.protected_domains",
        ),
    ];
    for (name, body, expected_field) in cases {
        let toml = format!("{}\n[dns_privacy]\n{}\n", minimal_toml(), body);
        let path = write_temp(&format!("dns-bad-{name}"), &toml);
        let err = GatewayConfig::load(&path).unwrap_err();
        match err {
            ConfigError::Invalid { field, .. } => assert!(
                field.starts_with(expected_field) || field == expected_field,
                "case {name}: {field}"
            ),
            other => panic!("case {name}: unexpected {other:?}"),
        }
    }
}

#[test]
fn loads_valid_encrypted_dns_config() {
    let toml = format!(
        r#"{}

[encrypted_dns]
kind = "doh"
endpoint = "https://dns.example.test/dns-query"
server_name = "dns.example.test"
timeout_ms = 1000
"#,
        minimal_toml()
    );
    let path = write_temp("encdns-ok", &toml);
    let cfg = GatewayConfig::load(&path).unwrap();
    let enc = cfg.encrypted_dns.as_ref().expect("encrypted_dns parsed");
    assert_eq!(enc.server_name, "dns.example.test");
}

#[test]
fn default_config_has_no_encrypted_dns() {
    let path = write_temp("encdns-default", minimal_toml());
    let cfg = GatewayConfig::load(&path).unwrap();
    assert!(cfg.encrypted_dns.is_none());
}

#[test]
fn rejects_invalid_encrypted_dns_config() {
    let toml = format!(
        r#"{}

[encrypted_dns]
kind = "doh"
endpoint = "http://dns.example.test/dns-query"
server_name = "dns.example.test"
timeout_ms = 1000
"#,
        minimal_toml()
    );
    let path = write_temp("encdns-bad", &toml);
    let err = GatewayConfig::load(&path).unwrap_err();
    match err {
        ConfigError::Invalid { field, .. } => assert!(field.starts_with("encrypted_dns")),
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn loads_valid_dns_runtime_config() {
    let toml = format!(
        r#"{}

[dns_runtime]
listen_addr = "127.0.0.1:5353"

[dns_privacy]
protected_domains = ["example.com"]

[encrypted_dns]
kind = "doh"
endpoint = "https://dns.example.test/dns-query"
server_name = "dns.example.test"
timeout_ms = 1000
"#,
        minimal_toml()
    );
    let path = write_temp("dnsrt-ok", &toml);
    let cfg = GatewayConfig::load(&path).unwrap();
    assert_eq!(
        cfg.dns_runtime.as_ref().unwrap().listen_addr,
        "127.0.0.1:5353"
    );
}

#[test]
fn rejects_dns_runtime_missing_dependencies() {
    let toml = format!(
        r#"{}

[dns_runtime]
listen_addr = "127.0.0.1:5353"
"#,
        minimal_toml()
    );
    let path = write_temp("dnsrt-missing", &toml);
    let err = GatewayConfig::load(&path).unwrap_err();
    match err {
        ConfigError::Invalid { field, .. } => assert!(
            field.contains("dns_runtime")
                || field.contains("dns_privacy")
                || field.contains("encrypted_dns")
        ),
        other => panic!("unexpected {other:?}"),
    }
}
