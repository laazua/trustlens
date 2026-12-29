# 快速开始：网关配置文件与 CLI 启动入口

## 1. 准备配置

```toml
listen_addr = "127.0.0.1:8080"

[[egresses]]
id = "egress-1"
kind = "http_proxy"
endpoint = "http://127.0.0.1:3128"
enabled = true

[policy]
default_egress_binding_id = "egress-1"
```

## 2. 查看帮助

```bash
cargo run -p gateway-entry -- --help
```

## 3. 启动

```bash
cargo run -p gateway-entry -- run --config ./config.toml
```
