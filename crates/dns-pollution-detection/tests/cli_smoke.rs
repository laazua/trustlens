use std::io::Write;
use std::process::{Command, Stdio};

#[test]
fn cli_outputs_structured_json_and_exit_code() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_dns-pollution-check"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let input = r#"{"observed_addresses":["1.1.1.1"],"trusted_baseline_addresses":["1.1.1.1"],"response_received":true}"#;
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["status"], "clean");
}

#[test]
fn cli_unknown_exit_code() {
    let out = Command::new(env!("CARGO_BIN_EXE_dns-pollution-check"))
        .args(["--input", r#"{"observed_addresses":["1.1.1.1"],"trusted_baseline_addresses":null,"response_received":true}"#])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(3));
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["status"], "unknown");
}
