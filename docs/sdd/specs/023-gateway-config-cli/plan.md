# 实施计划：网关配置文件与 CLI 启动入口

**分支**：`023-gateway-config-cli` | **日期**：2026-12-29 | **规格**：`/specs/023-gateway-config-cli/spec.md`

## 摘要

为 `gateway-entry` 增加最小 TOML 配置加载与 CLI 启动入口（`run --config <path>` / `--help`）。配置映射到现有 `RoutedGatewayEntryConfig` + egress connector，非法配置 Fail Closed。

## 技术背景

- Rust stable / edition 2024
- 依赖新增：`serde`/`serde_derive`/`toml`/`clap`（或手写最小参数解析；优先最小依赖）
- 测试：`cargo test -p gateway-entry`、`cargo test`
- 目标平台：Linux

## 宪章检查

通过（TDD/回归；配置校验 Fail Closed；不泄露敏感信息）。

## 项目结构

```text
crates/gateway-entry/src/config.rs        # 配置模型与加载/校验
crates/gateway-entry/src/bin/gateway_entry.rs  # CLI 入口
crates/gateway-entry/Cargo.toml            # bin + deps
crates/gateway-entry/tests/config_cli.rs   # 回归测试
```

## 复杂度追踪

无宪章违反项。
