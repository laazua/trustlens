mod common;

use common::{send_http_proxy_get, FakeEgress, MockHttpTarget};
use gateway_entry::config::{GatewayConfig, ConfigError};
use gateway_entry::GatewayEntry;
use std::collections::HashMap;
use std::io::Write;

fn write_temp(name: &str, content: &str) -> std::path::PathBuf {
    let mut p = std::env::temp_dir();
    p.push(format!("trustlens_{}_{}_{}", name, std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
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
    assert_eq!(cfg.policy.default_egress_binding_id.as_deref(), Some("egress-1"));
}

#[test]
fn rejects_missing_listen_addr() {
    let path = write_temp("missing", r#"
[[egresses]]
id = "egress-1"
kind = "http_proxy"
endpoint = "http://127.0.0.1:3128"

[policy]
default_egress_binding_id = "egress-1"
"#);
    let err = GatewayConfig::load(&path).unwrap_err();
    match err {
        ConfigError::Parse { .. } | ConfigError::Invalid { .. } => {}
        other => panic!("unexpected: {other:?}"),
    }
}

#[test]
fn rejects_empty_egresses() {
    let path = write_temp("empty", r#"
listen_addr = "127.0.0.1:8080"
egresses = []

[policy]
default_egress_binding_id = "egress-1"
"#);
    let err = GatewayConfig::load(&path).unwrap_err();
    match err {
        ConfigError::Invalid { field, .. } => assert_eq!(field, "egresses"),
        other => panic!("unexpected: {other:?}"),
    }
}

#[test]
fn rejects_invalid_kind() {
    let path = write_temp("kind", r#"
listen_addr = "127.0.0.1:8080"

[[egresses]]
id = "egress-1"
kind = "socks5"
endpoint = "http://127.0.0.1:3128"

[policy]
default_egress_binding_id = "egress-1"
"#);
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
    assert_eq!(routed.policy.default_egress_binding_id.as_deref(), Some("egress-1"));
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
    let out = bin().args(["run", "--config", "/no/such/config.toml"]).output().unwrap();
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
