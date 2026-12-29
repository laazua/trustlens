# 任务：网关真实代理链路端到端验收

**输入**：来自 `/specs/022-gateway-e2e-acceptance/` 的设计文档  
**前置条件**：`plan.md`（必需）、`spec.md`（必需）、`research.md`、`data-model.md`、`contracts/`、`quickstart.md`

**测试**：必需（回归保障）。

## 阶段 1：初始化

- [x] T001 确认 `crates/gateway-entry/tests/common/mod.rs` 可复用并建立基线（`cargo test -p gateway-entry`）

## 阶段 2：用户故事 1 - 本地一键验收脚本（优先级：P1）🎯 MVP

- [x] T002 [US1] 新增 `scripts/e2e-gateway-acceptance.sh`（默认运行本地 e2e；可选真实代理 smoke；失败非零退出）
- [x] T003 [US1] 运行 `bash scripts/e2e-gateway-acceptance.sh` 验证脚本默认路径

## 阶段 3：用户故事 2 - 可重复的端到端回归测试（优先级：P2）

- [x] T004 [US2] 新增 `crates/gateway-entry/tests/e2e_acceptance.rs` 覆盖 HTTP 成功、CONNECT 成功、拒绝/Fail Closed
- [x] T005 [US2] 运行 `cargo test -p gateway-entry --test e2e_acceptance` 修复到绿灯

## 阶段 4：完善与横切关注点

- [x] T006 [P] 对照 `specs/022-gateway-e2e-acceptance/quickstart.md` 核对验收命令与范围说明
- [x] T007 运行 `cargo test` 完成全工作区回归

## 依赖关系与执行顺序

- 阶段1→2→3→4

## 备注

- 回归测试不依赖外网；真实外部 smoke 仅显式启用
