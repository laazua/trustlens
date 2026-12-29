# 实施计划：网关真实代理链路端到端验收

**分支**：`022-gateway-e2e-acceptance` | **日期**：2026-12-29 | **规格**：`/specs/022-gateway-e2e-acceptance/spec.md`

## 摘要

提供本地可运行验收脚本与不依赖外网的端到端回归测试：脚本默认执行本地 e2e 测试；可选执行真实外部代理 smoke test（需显式环境变量）。回归测试覆盖 HTTP 代理、CONNECT 成功路径与拒绝/Fail Closed 路径。

## 技术背景

- Rust stable / edition 2024
- 依赖：现有 `gateway-entry`、测试 common helpers
- 测试：`cargo test -p gateway-entry --test e2e_acceptance`、`cargo test`
- 脚本：`scripts/e2e-gateway-acceptance.sh`

## 宪章检查

通过（TDD/回归；不引入敏感信息泄露；最小改动）。

## 项目结构

```text
scripts/e2e-gateway-acceptance.sh
crates/gateway-entry/tests/e2e_acceptance.rs
specs/022-gateway-e2e-acceptance/{plan,research,data-model,quickstart,contracts/,tasks.md}
```

## 复杂度追踪

无宪章违反项。
