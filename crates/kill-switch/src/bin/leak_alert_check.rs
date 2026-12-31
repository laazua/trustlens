use dns_leak_detection::{DnsLeakEvidence, DnsLeakStatus, detect};
use kill_switch::{KillSwitchPolicy, decide};
use leak_alert::{AlertReport, AlertStatus, LeakEvent, to_alert_report};
use serde::Serialize;
use std::io::{self, Read};

#[derive(Serialize)]
struct RuntimeOutput {
    report: AlertReport,
    decision: kill_switch::KillSwitchDecision,
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!(
            "leak-alert-check: 读取 DNS 泄漏证据 JSON(stdin 或 --input <json>)，输出告警报告与阻断决策 JSON"
        );
        println!("退出码: 0=ok/allow, 2=leak_detected/block, 3=invalid/block");
        return;
    }
    let input = match read_input(&args) {
        Ok(v) => v,
        Err(e) => exit_invalid(&e),
    };
    let evidence: DnsLeakEvidence = match serde_json::from_str(&input) {
        Ok(v) => v,
        Err(e) => exit_invalid(&format!("invalid json: {e}")),
    };
    let det = detect(&evidence);
    let report = match det.status {
        DnsLeakStatus::Unknown => AlertReport {
            status: AlertStatus::Invalid,
            alerts: vec![],
        },
        DnsLeakStatus::LeakDetected | DnsLeakStatus::Pass => {
            let event = LeakEvent {
                source: "dns-leak-detection".into(),
                kind: "dns_leak".into(),
                leaked: det.status == DnsLeakStatus::LeakDetected,
                detail: format!("dns_leak_status={:?}", det.status),
            };
            match to_alert_report(&[event]) {
                Ok(r) => r,
                Err(e) => exit_invalid(&e.to_string()),
            }
        }
    };
    let decision = decide(&KillSwitchPolicy::default(), &report);
    let out = RuntimeOutput { report, decision };
    println!("{}", serde_json::to_string(&out).unwrap());
    std::process::exit(match out.report.status {
        AlertStatus::Ok => 0,
        AlertStatus::LeakDetected => 2,
        AlertStatus::Invalid => 3,
    });
}

fn read_input(args: &[String]) -> Result<String, String> {
    if let Some(pos) = args.iter().position(|a| a == "--input") {
        return args
            .get(pos + 1)
            .cloned()
            .ok_or_else(|| "missing --input value".to_string());
    }
    let mut buf = String::new();
    io::stdin()
        .read_to_string(&mut buf)
        .map_err(|e| e.to_string())?;
    let buf = buf.trim().to_string();
    if buf.is_empty() {
        return Err("no input: provide --input <json> or stdin".to_string());
    }
    Ok(buf)
}

fn exit_invalid(msg: &str) -> ! {
    let report = AlertReport {
        status: AlertStatus::Invalid,
        alerts: vec![],
    };
    let decision = decide(&KillSwitchPolicy::default(), &report);
    let out = RuntimeOutput { report, decision };
    eprintln!("{}", msg);
    println!("{}", serde_json::to_string(&out).unwrap());
    std::process::exit(3);
}
