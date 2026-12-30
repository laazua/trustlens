mod common;

use common::{FakeEgress, MockHttpTarget, send_http_proxy_get};
use gateway_entry::config::GatewayConfig;
use gateway_entry::{EgressHealthState, GatewayEntry};
use std::collections::HashMap;
use std::net::TcpListener;
use std::time::Duration;

fn write_temp(name: &str, content: &str) -> std::path::PathBuf {
    let mut p = std::env::temp_dir();
    p.push(format!(
        "trustlens_health_{}_{}_{}",
        name,
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&p).unwrap();
    let file = p.join("config.toml");
    std::fs::write(&file, content).unwrap();
    file
}

fn open_port() -> (TcpListener, u16) {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    (l, port)
}

fn closed_port() -> u16 {
    let (l, port) = open_port();
    drop(l);
    port
}

fn health_toml(
    interval_ms: u64,
    timeout_ms: u64,
    egresses: &[(&str, u16)],
    ids: &[&str],
) -> String {
    let mut s = String::from("listen_addr = \"127.0.0.1:0\"\n\n");
    for (id, port) in egresses {
        s.push_str(&format!(
            "[[egresses]]\nid = \"{id}\"\nkind = \"http_proxy\"\nendpoint = \"http://127.0.0.1:{port}\"\nenabled = true\n\n"
        ));
    }
    s.push_str(&format!(
        "[policy]\ndefault_egress_binding_id = \"{}\"\n\n",
        egresses[0].0
    ));
    let ids_toml = ids
        .iter()
        .map(|x| format!("\"{x}\""))
        .collect::<Vec<_>>()
        .join(", ");
    s.push_str(&format!(
        "[health_check]\ninterval_ms = {interval_ms}\ntimeout_ms = {timeout_ms}\negress_ids = [{ids_toml}]\n"
    ));
    s
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn initial_probe_marks_healthy_then_periodic_refresh_marks_unhealthy() {
    let (listener, port) = open_port();
    let toml = health_toml(30, 200, &[("eg-a", port)], &["eg-a"]);
    let path = write_temp("probe-refresh", &toml);
    let cfg = GatewayConfig::load(&path).unwrap();
    let (routed, connectors) = cfg.into_runtime().unwrap();
    let health_view = routed.health_view.clone().expect("health_view wired");
    assert_eq!(
        health_view.health_status("eg-a"),
        EgressHealthState::Unknown
    );

    let mut entry = GatewayEntry::new(routed, connectors).unwrap();
    entry.start().await.unwrap();
    assert_eq!(
        health_view.health_status("eg-a"),
        EgressHealthState::Healthy,
        "initial probe should run during start"
    );

    drop(listener);
    tokio::time::sleep(Duration::from_millis(180)).await;
    assert_eq!(
        health_view.health_status("eg-a"),
        EgressHealthState::Unhealthy,
        "periodic probe should refresh to unhealthy"
    );

    entry.stop().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn probe_errors_do_not_leak_credentials() {
    let secret_port = closed_port();
    let endpoints = HashMap::from([(
        "eg-secret".to_string(),
        format!("http://user:supersecret@127.0.0.1:{secret_port}"),
    )]);
    let probe = gateway_entry::EndpointHealthProbe::new(endpoints, Duration::from_millis(100));
    let checker = egress_health::HealthChecker::new(probe);
    let result = checker.check("eg-secret").await;
    assert_eq!(result.status, egress_health::EgressHealthStatus::Unhealthy);
    let reason = result.reason.unwrap_or_default().to_lowercase();
    assert!(!reason.contains("secret"));
    assert!(!reason.contains("user"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn unhealthy_primary_skipped_and_all_unhealthy_fails_closed() {
    let target = MockHttpTarget::start("via-backup");
    let (backup_listener, backup_port) = open_port();
    let primary_port = closed_port();
    let toml = format!(
        "{}\n[failover.candidates_by_primary]\nprimary = [\"backup\"]\n",
        health_toml(
            60000,
            200,
            &[("primary", primary_port), ("backup", backup_port)],
            &["primary", "backup"]
        )
    );
    let path = write_temp("probe-failover", &toml);
    let cfg = GatewayConfig::load(&path).unwrap();
    let (routed, _) = cfg.into_runtime().unwrap();
    let primary = FakeEgress::ok_to("primary", target.addr());
    let backup = FakeEgress::ok_to("backup", target.addr());
    let primary_calls = primary.calls.clone();
    let backup_calls = backup.calls.clone();
    let mut entry = GatewayEntry::new(
        routed,
        HashMap::from([
            ("primary".to_string(), primary),
            ("backup".to_string(), backup),
        ]),
    )
    .unwrap();
    entry.start().await.unwrap();
    let out = send_http_proxy_get(&entry.status().listen_addr, "example.com", "/");
    assert!(out.contains("200 OK"));
    assert!(out.contains("via-backup"));
    assert!(primary_calls.lock().unwrap().is_empty());
    assert_eq!(backup_calls.lock().unwrap().len(), 1);
    drop(backup_listener);
    entry.stop().await.unwrap();

    // 全不健康：两个端点都不可连接，必须拒绝且不调用任何 connector。
    let p2 = closed_port();
    let b2 = closed_port();
    let toml2 = format!(
        "{}\n[failover.candidates_by_primary]\nprimary = [\"backup\"]\n",
        health_toml(
            60000,
            100,
            &[("primary", p2), ("backup", b2)],
            &["primary", "backup"]
        )
    );
    let path2 = write_temp("probe-all-bad", &toml2);
    let cfg2 = GatewayConfig::load(&path2).unwrap();
    let (routed2, _) = cfg2.into_runtime().unwrap();
    let primary2 = FakeEgress::ok_to("primary", target.addr());
    let backup2 = FakeEgress::ok_to("backup", target.addr());
    let pc2 = primary2.calls.clone();
    let bc2 = backup2.calls.clone();
    let mut entry2 = GatewayEntry::new(
        routed2,
        HashMap::from([
            ("primary".to_string(), primary2),
            ("backup".to_string(), backup2),
        ]),
    )
    .unwrap();
    entry2.start().await.unwrap();
    let out2 = send_http_proxy_get(&entry2.status().listen_addr, "example.com", "/");
    assert!(out2.contains("502"));
    assert!(!out2.contains("via-backup"));
    assert!(pc2.lock().unwrap().is_empty());
    assert!(bc2.lock().unwrap().is_empty());
    entry2.stop().await.unwrap();
}
