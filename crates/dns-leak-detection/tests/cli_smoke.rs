use std::io::Write;
use std::process::{Command, Stdio};

#[test]
fn cli_outputs_structured_json_and_exit_code() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_dns-leak-check"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let input = r#"{"dns_protection_enabled":true,"protected_query_handled_by_gateway":true,"bypass_signal_observed":false}"#;
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["status"], "pass");
    assert!(v["checks"].is_array());
}

#[test]
fn cli_unknown_exit_code() {
    let out = Command::new(env!("CARGO_BIN_EXE_dns-leak-check"))
        .args(["--input", r#"{"dns_protection_enabled":false,"protected_query_handled_by_gateway":null,"bypass_signal_observed":null}"#])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(3));
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["status"], "unknown");
}
