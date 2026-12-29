# 任务：出口故障切换

**输入**：来自 `/specs/013-egress-failover/` 的设计文档  
**前置条件**：`plan.md`（必需）、`spec.md`（必需）、`research.md`、`data-model.md`、`contracts/`、`quickstart.md`

**测试**：必需（宪章要求 TDD/回归保障；FR-007 要求故障切换回归测试）。先写失败/回归测试，再实现，最后回归。

**组织方式**：按用户故事分组，使每个故事都能独立实现和测试。

## 格式：`[ID] [P?] [Story] 描述`

- **[P]**：可并行执行（不同文件，且无未完成依赖）
- **[Story]**：任务所属用户故事（`[US1]`、`[US2]`、`[US3]`）
- 每个任务都包含准确文件路径

## 路径约定

- 入口与转发：`crates/gateway-entry/src/`
- 测试：`crates/gateway-entry/tests/`
- 兼容修正：`crates/app-isolation/src/`

## 阶段 1：初始化（共享基础设施）

**目的**：确认基线并准备 failover 测试骨架

- [x] T001 运行 `cargo test -p gateway-entry` 确认变更前基线通过
- [x] T002 创建 `crates/gateway-entry/tests/failover.rs` 测试骨架与公共构造辅助

---

## 阶段 2：基础能力（阻塞前置条件）

**目的**：建立健康视图与 failover 配置模型

- [x] T003 在 `crates/gateway-entry/src/model.rs`、`crates/gateway-entry/src/lib.rs` 定义并导出 `EgressHealthState`、`HealthView`、`FailoverConfig`（见 `data-model.md`：`EgressHealthState`、`HealthView.health_status(egress_id)`、`FailoverConfig.candidates_by_primary`、`FailoverConfig.try_unknown`）
- [x] T004 在 `crates/gateway-entry/src/model.rs`、`crates/gateway-entry/src/entry.rs` 为 `RoutedGatewayEntryConfig`/`GatewayEntry` 接入可选 `failover` 与 `health_view` 字段（默认不启用，保持兼容；见 `data-model.md`：`FailoverConfig.candidates_by_primary`）
- [x] T005 同步修正 `crates/app-isolation/src/manager.rs`、`crates/app-isolation/src/validate.rs` 中 `RoutedGatewayEntryConfig` 字面量的新增字段兼容
- [x] T006 运行 `cargo test -p gateway-entry -p app-isolation` 确认基础改动编译通过

**检查点**：可开始用户故事测试

---

## 阶段 3：用户故事 1 - 异常时切换到可用出口（优先级：P1）🎯 MVP

**目标**：主出口异常时切换到健康备选并成功转发

**独立测试**：主不健康+备健康时请求成功；主连接失败+备成功时请求成功

### 用户故事 1 的测试（先写失败测试）⚠️

- [x] T007 [US1] 在 `crates/gateway-entry/tests/failover.rs` 编写主出口不健康切换到健康备选的回归测试（见 `data-model.md`：`EgressHealthState`、`FailoverConfig.candidates_by_primary`）
- [x] T008 [US1] 在 `crates/gateway-entry/tests/failover.rs` 编写主出口连接失败后切换到备选成功的回归测试（见 `data-model.md`：`EgressSelection.failover_used`）

### 用户故事 1 的实现

- [x] T009 [US1] 在 `crates/gateway-entry/src/proxy.rs` 实现候选列表构建与按健康状态排序/过滤（Healthy 优先、Unknown 次之、Unhealthy 跳过；见 `data-model.md`：`FailoverConfig.candidates_by_primary`、`FailoverConfig.try_unknown`）
- [x] T010 [US1] 在 `crates/gateway-entry/src/proxy.rs` 实现连接失败后的顺序切换与成功返回（见 `data-model.md`：`EgressSelection.selected_egress_id`、`EgressSelection.failover_used`）
- [x] T011 [US1] 运行 `cargo test -p gateway-entry --test failover` 修复到绿灯

**检查点**：US1 可独立通过

---

## 阶段 4：用户故事 2 - 无可用出口时 Fail Closed（优先级：P2）

**目标**：无可用出口时拒绝请求，不直连

**独立测试**：全不健康/全连接失败时返回拒绝，且无直连回退

### 用户故事 2 的测试（先写失败测试）⚠️

- [x] T012 [US2] 在 `crates/gateway-entry/tests/failover.rs` 编写全部候选不可用时 Fail Closed 的回归测试（见 `data-model.md`：`FailoverConfig.candidates_by_primary`、`EgressSelection.reason`）
- [x] T013 [US2] 在 `crates/gateway-entry/tests/failover.rs` 编写 allowlist 拒绝不触发 failover 转发的回归测试（见 `data-model.md`：`FailoverConfig.candidates_by_primary`）

### 用户故事 2 的实现

- [x] T014 [US2] 在 `crates/gateway-entry/src/proxy.rs` 完善候选耗尽错误路径（Fail Closed，明确非敏感原因；见 `data-model.md`：`EgressSelection.reason`）
- [x] T015 [US2] 运行 `cargo test -p gateway-entry --test failover` 修复到绿灯

**检查点**：US1 与 US2 可独立运行

---

## 阶段 5：用户故事 3 - 切换决策可解释且不泄露敏感信息（优先级：P3）

**目标**：失败/切换原因可观测但不泄露敏感信息

**独立测试**：错误/审计原因不含凭据

### 用户故事 3 的测试（先写失败测试）⚠️

- [x] T016 [US3] 在 `crates/gateway-entry/tests/failover.rs` 编写失败原因不泄露敏感信息的回归测试（见 `data-model.md`：`EgressSelection.reason`）

### 用户故事 3 的实现

- [x] T017 [US3] 在 `crates/gateway-entry/src/proxy.rs` 校正 failover 错误与审计原因摘要为非敏感文本（见 `data-model.md`：`EgressSelection.reason`）
- [x] T018 [US3] 运行 `cargo test -p gateway-entry --test failover` 修复到绿灯

**检查点**：所有用户故事可独立工作

---

## 阶段 6：完善与横切关注点

**目的**：全量回归

- [x] T019 [P] 对照 `specs/013-egress-failover/quickstart.md` 核对验收命令与范围说明
- [x] T020 运行 `cargo test -p gateway-entry` 与 `cargo test` 完成全工作区回归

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

- T019 可在测试稳定后并行核对

## 实施策略

### MVP 优先（仅用户故事 1）

1. 完成阶段 1-2
2. 完成 US1（T007-T011）
3. **暂停并验证**：`cargo test -p gateway-entry --test failover`

### 增量交付

1. 配置与 HealthView 接口就绪
2. US1：异常切换成功
3. US2：耗尽 Fail Closed 且不绕过安全判定
4. US3：原因脱敏
5. 全工作区回归

## 备注

- 所有任务遵循 `- [ ] T### [P?] [US?] ...` 格式
- 受约束字段已引用 `data-model.md` 的 `Entity.field`
- 本期不覆盖复杂负载均衡与跨进程编排
