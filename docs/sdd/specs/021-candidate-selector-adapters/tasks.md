# 任务：候选出口选择适配器

**输入**：来自 `/specs/021-candidate-selector-adapters/` 的设计文档  
**前置条件**：`plan.md`（必需）、`spec.md`（必需）、`research.md`、`data-model.md`、`contracts/`、`quickstart.md`

**测试**：必需（TDD/回归保障）。

## 阶段 1：初始化

- [x] T001 在 `crates/gateway-entry/Cargo.toml` 增加 `egress-rotation`、`egress-load-balance` 依赖并确认 `cargo test -p gateway-entry` 基线通过

## 阶段 2：基础能力

- [x] T002 在 `crates/gateway-entry/src/adapters.rs`、`crates/gateway-entry/src/lib.rs` 创建并导出 `RotationCandidateSelector`/`LoadBalanceCandidateSelector`（见 `data-model.md`：`RotationCandidateSelector.policy`、`LoadBalanceCandidateSelector.balancer`）

## 阶段 3：用户故事 1 - 轮换策略接入网关候选选择（优先级：P1）🎯 MVP

- [x] T003 [US1] 在 `crates/gateway-entry/tests/selector_adapters.rs` 编写轮换适配器接入回归测试（见 `data-model.md`：`RotationCandidateSelector.policy`）
- [x] T004 [US1] 在 `crates/gateway-entry/src/adapters.rs` 实现 `RotationCandidateSelector`（空候选返回空列表）（见 `data-model.md`：`RotationCandidateSelector.policy`）
- [x] T005 [US1] 运行 `cargo test -p gateway-entry --test selector_adapters` 修复到绿灯

## 阶段 4：用户故事 2 - 负载均衡策略接入网关候选选择（优先级：P2）

- [x] T006 [US2] 在 `crates/gateway-entry/tests/selector_adapters.rs` 编写负载均衡适配器接入回归测试（见 `data-model.md`：`LoadBalanceCandidateSelector.balancer`）
- [x] T007 [US2] 在 `crates/gateway-entry/src/adapters.rs` 实现 `LoadBalanceCandidateSelector`（空候选返回空列表）（见 `data-model.md`：`LoadBalanceCandidateSelector.balancer`）
- [x] T008 [US2] 运行 `cargo test -p gateway-entry --test selector_adapters` 修复到绿灯

## 阶段 5：完善与横切关注点

- [x] T009 [P] 对照 `specs/021-candidate-selector-adapters/quickstart.md` 核对验收命令与范围说明
- [x] T010 运行 `cargo test` 完成全工作区回归

## 依赖关系与执行顺序

- 阶段1→2→3(US1 MVP)→4(US2)→5

## 备注

- 受约束字段已引用 `data-model.md` 的 `Entity.field`
