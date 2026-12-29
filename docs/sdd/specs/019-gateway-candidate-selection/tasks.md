# 任务：网关候选出口选择接线

**输入**：来自 `/specs/019-gateway-candidate-selection/` 的设计文档  
**前置条件**：`plan.md`（必需）、`spec.md`（必需）、`research.md`、`data-model.md`、`contracts/`、`quickstart.md`

**测试**：必需（TDD/回归保障）。先写测试，再实现，最后回归。

## 阶段 1：初始化

- [x] T001 运行 `cargo test -p gateway-entry` 确认变更前基线通过

## 阶段 2：基础能力

- [x] T002 在 `crates/gateway-entry/src/model.rs`、`crates/gateway-entry/src/lib.rs` 定义并导出 `CandidateSelector` trait（见 `data-model.md`：`CandidateSelector.select(&self, primary: &str, candidates: &[String])`）
- [x] T003 在 `crates/gateway-entry/src/model.rs` 为 `RoutedGatewayEntryConfig` 增加 `candidate_selector` 字段（见 `data-model.md`：`RoutedGatewayEntryConfig.candidate_selector`），并更新 `crates/app-isolation/src/manager.rs` 等现有构造点保持兼容

## 阶段 3：用户故事 1 - 按策略选择转发候选（优先级：P1）🎯 MVP

**独立测试**：注入 selector 后按 selector 顺序使用出口；无 selector 行为不变

- [x] T004 [US1] 在 `crates/gateway-entry/tests/candidate_selection.rs` 编写 selector 生效与默认兼容回归测试（见 `data-model.md`：`CandidateSelector.select(&self, primary: &str, candidates: &[String])`、`RoutedGatewayEntryConfig.candidate_selector`）
- [x] T005 [US1] 在 `crates/gateway-entry/src/proxy.rs` 接入 selector（候选构建后应用；见 `data-model.md`：`CandidateSelector.select(&self, primary: &str, candidates: &[String])`）
- [x] T006 [US1] 运行 `cargo test -p gateway-entry --test candidate_selection` 修复到绿灯

## 阶段 4：用户故事 2 - 接线不破坏安全边界（优先级：P2）

**独立测试**：selector 返回空候选时 Fail Closed

- [x] T007 [US2] 在 `crates/gateway-entry/tests/candidate_selection.rs` 编写空候选 Fail Closed 回归测试（见 `data-model.md`：`CandidateSelector.select(&self, primary: &str, candidates: &[String])`）
- [x] T008 [US2] 在 `crates/gateway-entry/src/proxy.rs` 完善空候选 Fail Closed 与错误审计路径（见 `data-model.md`：`RoutedGatewayEntryConfig.candidate_selector`）
- [x] T009 [US2] 运行 `cargo test -p gateway-entry --test candidate_selection` 修复到绿灯

## 阶段 5：完善与横切关注点

- [x] T010 [P] 对照 `specs/019-gateway-candidate-selection/quickstart.md` 核对验收命令与范围说明
- [x] T011 运行 `cargo test -p gateway-entry` 与 `cargo test` 完成全工作区回归

## 依赖关系与执行顺序

- 阶段1→2→3(US1 MVP)→4(US2)→5
- T010 可在测试稳定后并行核对

## 实施策略

- MVP：完成到 T006
- 增量：空候选 Fail Closed + 全量回归

## 备注

- 受约束字段已引用 `data-model.md` 的 `Entity.field`
- 不改变默认行为；不绕过 allowlist/domain policy/kill switch/审计
