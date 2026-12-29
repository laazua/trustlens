# 任务：出口负载均衡

**输入**：来自 `/specs/017-egress-load-balance/` 的设计文档  
**前置条件**：`plan.md`（必需）、`spec.md`（必需）、`research.md`、`data-model.md`、`contracts/`、`quickstart.md`

**测试**：必需（TDD/回归保障）。先写测试，再实现，最后回归。

## 格式：`[ID] [P?] [Story] 描述`

## 阶段 1：初始化

- [x] T001 创建 `crates/egress-load-balance/Cargo.toml`、`crates/egress-load-balance/src/lib.rs` 并在 `Cargo.toml` 注册 workspace 成员
- [x] T002 运行 `cargo test -p egress-load-balance` 建立空 crate 基线

## 阶段 2：基础能力

- [x] T003 在 `crates/egress-load-balance/src/model.rs`、`crates/egress-load-balance/src/balancer.rs`、`crates/egress-load-balance/src/lib.rs` 定义并导出 `BalancePool`/`BalanceDecision`/`LoadBalancer`（见 `data-model.md`：`BalancePool.candidates`、`BalanceDecision.selected_id`、`BalanceDecision.index`、`LoadBalancer.select(&self, pool: &BalancePool)`）

## 阶段 3：用户故事 1 - 在多节点间分配流量（优先级：P1）🎯 MVP

**独立测试**：连续分配覆盖多个节点；单候选稳定

- [x] T004 [US1] 在 `crates/egress-load-balance/tests/balance.rs` 编写 round-robin 分配与单候选回归测试（见 `data-model.md`：`BalancePool.candidates`、`BalanceDecision.selected_id`）
- [x] T005 [US1] 在 `crates/egress-load-balance/src/balancer.rs` 实现 `RoundRobinBalancer`（见 `data-model.md`：`LoadBalancer.select(&self, pool: &BalancePool)`、`BalanceDecision.index`）
- [x] T006 [US1] 运行 `cargo test -p egress-load-balance --test balance` 修复到绿灯

## 阶段 4：用户故事 2 - 分配策略可替换（优先级：P2）

**独立测试**：空池 Fail Closed；自定义策略可替换

- [x] T007 [US2] 在 `crates/egress-load-balance/tests/balance.rs` 编写空池 Fail Closed 与自定义 `LoadBalancer` 替换回归测试（见 `data-model.md`：`BalancePool.candidates`、`LoadBalancer.select(&self, pool: &BalancePool)`）
- [x] T008 [US2] 在 `crates/egress-load-balance/src/balancer.rs` 完善空池错误路径并确认 trait 可替换导出（见 `data-model.md`：`BalancePool.candidates`）
- [x] T009 [US2] 运行 `cargo test -p egress-load-balance --test balance` 修复到绿灯

## 阶段 5：完善与横切关注点

- [x] T010 [P] 对照 `specs/017-egress-load-balance/quickstart.md` 核对验收命令与范围说明
- [x] T011 运行 `cargo test -p egress-load-balance` 与 `cargo test` 完成全工作区回归

## 依赖关系与执行顺序

- 阶段1→2→3(US1 MVP)→4(US2)→5
- T010 可在测试稳定后并行核对

## 实施策略

- MVP：完成到 T006
- 增量：再完成空池/替换与全量回归

## 备注

- 受约束字段已引用 `data-model.md` 的 `Entity.field`
- 本期不接入转发路径，不含加权/动态负载感知
