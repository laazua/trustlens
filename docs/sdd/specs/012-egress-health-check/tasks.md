# 任务：出口健康检查

**输入**：来自 `/specs/012-egress-health-check/` 的设计文档  
**前置条件**：`plan.md`（必需）、`spec.md`（必需）、`research.md`、`data-model.md`、`contracts/`、`quickstart.md`

**测试**：必需（宪章要求 TDD/回归保障；FR-006 要求健康检查回归测试）。先写失败/回归测试，再实现，最后回归。

**组织方式**：按用户故事分组，使每个故事都能独立实现和测试。

## 格式：`[ID] [P?] [Story] 描述`

- **[P]**：可并行执行（不同文件，且无未完成依赖）
- **[Story]**：任务所属用户故事（`[US1]`、`[US2]`、`[US3]`）
- 每个任务都包含准确文件路径

## 路径约定

- 新 crate：`crates/egress-health/src/`
- 测试：`crates/egress-health/tests/`
- workspace：`Cargo.toml`

## 阶段 1：初始化（共享基础设施）

**目的**：创建独立 crate

- [x] T001 创建 `crates/egress-health/Cargo.toml`、`crates/egress-health/src/lib.rs` 并在 `Cargo.toml` 注册 workspace 成员
- [x] T002 运行 `cargo test -p egress-health` 建立空 crate 基线

---

## 阶段 2：基础能力（阻塞前置条件）

**目的**：建立模型与探测接口

- [x] T003 在 `crates/egress-health/src/model.rs`、`crates/egress-health/src/probe.rs`、`crates/egress-health/src/lib.rs` 定义并导出 `EgressHealthStatus`/`EgressHealthCheckResult`/`EgressHealthProbe`（见 `data-model.md`：`EgressHealthCheckResult.egress_id`、`EgressHealthCheckResult.status`、`EgressHealthCheckResult.latency_ms`、`EgressHealthCheckResult.reason`、`EgressHealthCheckResult.checked_at_ms`）

**检查点**：可开始用户故事测试

---

## 阶段 3：用户故事 1 - 检测出口可用性（优先级：P1）🎯 MVP

**目标**：可用/不可用出口被正确分类

**独立测试**：健康探测返回 healthy；失败探测返回 unhealthy

### 用户故事 1 的测试（先写失败测试）⚠️

- [x] T004 [US1] 在 `crates/egress-health/tests/health_check.rs` 编写健康与不健康探测结果的回归测试（见 `data-model.md`：`EgressHealthCheckResult.status`、`EgressHealthCheckResult.reason`、`EgressHealthCheckResult.latency_ms`）

### 用户故事 1 的实现

- [x] T005 [US1] 在 `crates/egress-health/src/checker.rs` 实现按需健康检查逻辑（调用 `EgressHealthProbe`、计时、生成结果；见 `data-model.md`：`EgressHealthCheckResult.egress_id`、`EgressHealthCheckResult.checked_at_ms`）
- [x] T006 [US1] 运行 `cargo test -p egress-health --test health_check` 修复到绿灯

**检查点**：US1 可独立通过

---

## 阶段 4：用户故事 2 - 查询出口健康状态（优先级：P2）

**目标**：可查询最近状态，未知返回 unknown

**独立测试**：检查后可查询；未检查返回 unknown；多出口互不影响

### 用户故事 2 的测试（先写失败测试）⚠️

- [x] T007 [US2] 在 `crates/egress-health/tests/health_check.rs` 编写最近状态查询、未知状态与多出口隔离的回归测试（见 `data-model.md`：`HealthCheckStore.last_results`、`EgressHealthStatus`）

### 用户故事 2 的实现

- [x] T008 [US2] 在 `crates/egress-health/src/checker.rs` 实现最近结果存储与按 `egress_id` 查询（见 `data-model.md`：`HealthCheckStore.last_results`）
- [x] T009 [US2] 运行 `cargo test -p egress-health --test health_check` 修复到绿灯

**检查点**：US1 与 US2 可独立运行

---

## 阶段 5：用户故事 3 - 健康检查不泄露敏感信息（优先级：P3）

**目标**：失败原因不含敏感信息

**独立测试**：失败结果 reason 不含 password/authorization

### 用户故事 3 的测试（先写失败测试）⚠️

- [x] T010 [US3] 在 `crates/egress-health/tests/health_check.rs` 编写失败原因不泄露敏感信息的回归测试（见 `data-model.md`：`EgressHealthCheckResult.reason`）

### 用户故事 3 的实现

- [x] T011 [US3] 在 `crates/egress-health/src/checker.rs` 校正失败原因记录策略（仅非敏感摘要；见 `data-model.md`：`EgressHealthCheckResult.reason`）
- [x] T012 [US3] 运行 `cargo test -p egress-health --test health_check` 修复到绿灯

**检查点**：所有用户故事可独立工作

---

## 阶段 6：完善与横切关注点

**目的**：全量回归

- [x] T013 [P] 对照 `specs/012-egress-health-check/quickstart.md` 核对验收命令与范围说明
- [x] T014 运行 `cargo test -p egress-health` 与 `cargo test` 完成全工作区回归

---

## 依赖关系与执行顺序

### 阶段依赖

- **初始化（阶段 1）**：无依赖
- **基础能力（阶段 2）**：依赖阶段 1
- **US1（阶段 3）**：依赖阶段 2（MVP）
- **US2（阶段 4）**：依赖 US1
- **US3（阶段 5）**：依赖 US1
- **完善（阶段 6）**：依赖所有故事完成

### 并行机会

- T013 可在测试稳定后并行核对

## 实施策略

### MVP 优先（仅用户故事 1）

1. 完成阶段 1-2
2. 完成 US1（T004-T006）
3. **暂停并验证**：`cargo test -p egress-health --test health_check`

### 增量交付

1. crate 与模型就绪
2. US1：健康/不健康判定
3. US2：状态查询与多出口隔离
4. US3：脱敏校正
5. 全工作区回归

## 备注

- 所有任务遵循 `- [ ] T### [P?] [US?] ...` 格式
- 受约束字段已引用 `data-model.md` 的 `Entity.field`
- 本期不覆盖后台调度与 EG-007 自动故障切换
