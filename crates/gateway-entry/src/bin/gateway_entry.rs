use gateway_entry::GatewayEntry;
use gateway_entry::config::GatewayConfig;
use std::env;

fn print_help() {
    println!(
        "gateway-entry\n\nUSAGE:\n  gateway-entry run --config <path>\n  gateway-entry --help\n\nOPTIONS:\n  --config <path>   Path to TOML config file\n  --help            Show this help"
    );
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() <= 1 || args.iter().any(|a| a == "--help" || a == "-h") {
        print_help();
        if args.len() <= 1 {
            std::process::exit(2);
        }
        return;
    }
    match args.get(1).map(|s| s.as_str()) {
        Some("run") => {
            let mut config_path: Option<String> = None;
            let mut i = 2;
            while i < args.len() {
                match args[i].as_str() {
                    "--config" => {
                        i += 1;
                        config_path = args.get(i).cloned();
                    }
                    other => {
                        eprintln!("unknown argument: {other}");
                        std::process::exit(2);
                    }
                }
                i += 1;
            }
            let Some(config_path) = config_path else {
                eprintln!("missing --config <path>");
                std::process::exit(2);
            };
            let cfg = match GatewayConfig::load(&config_path) {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("config error: {e}");
                    std::process::exit(1);
                }
            };
            let (routed, connectors) = match cfg.into_runtime() {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("config error: {e}");
                    std::process::exit(1);
                }
            };
            let mut entry = match GatewayEntry::new(routed, connectors) {
                Ok(e) => e,
                Err(e) => {
                    eprintln!("start error: {e}");
                    std::process::exit(1);
                }
            };
            if let Err(e) = entry.start().await {
                eprintln!("start error: {e}");
                std::process::exit(1);
            }
            let status = entry.status();
            println!("gateway-entry listening on {}", status.listen_addr);
            // wait for ctrl-c
            let _ = tokio::signal::ctrl_c().await;
            let _ = entry.stop().await;
        }
        Some(other) => {
            eprintln!("unknown command: {other}");
            std::process::exit(2);
        }
        None => {
            print_help();
            std::process::exit(2);
        }
    }
}
