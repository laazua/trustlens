# 快速开始：网关真实代理链路端到端验收

## 前置条件

- Rust stable 工具链
- bash

## 1. 运行本地验收脚本（默认，不依赖外网）

```bash
bash scripts/e2e-gateway-acceptance.sh
```

## 2. 直接运行 e2e 回归测试

```bash
cargo test -p gateway-entry --test e2e_acceptance
```

## 3. 可选真实外部代理 smoke（需显式启用）

```bash
RUN_REAL_PROXY_SMOKE=1 PROXY_URL=http://127.0.0.1:7890 bash scripts/e2e-gateway-acceptance.sh
```
