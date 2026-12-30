use dns_pollution_detection::{DnsPollutionEvidence, DnsPollutionStatus, detect};
use std::io::{self, Read};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!(
            "dns-pollution-check: 读取 JSON 证据(stdin 或 --input <json>)，输出 DNS 污染检测报告 JSON"
        );
        println!("退出码: 0=clean, 2=polluted, 3=unknown");
        return;
    }
    let input = read_input(&args).unwrap_or_else(|e| {
        eprintln!("{{\"error\":\"{}\"}}", e);
        std::process::exit(3);
    });
    let evidence: DnsPollutionEvidence = serde_json::from_str(&input).unwrap_or_else(|e| {
        eprintln!("{{\"error\":\"invalid json: {}\"}}", e);
        std::process::exit(3);
    });
    let report = detect(&evidence);
    println!("{}", serde_json::to_string(&report).unwrap());
    std::process::exit(match report.status {
        DnsPollutionStatus::Clean => 0,
        DnsPollutionStatus::Polluted => 2,
        DnsPollutionStatus::Unknown => 3,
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
