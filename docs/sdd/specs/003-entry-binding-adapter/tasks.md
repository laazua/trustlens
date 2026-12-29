# 任务：入口与出口绑定模型集成

**输入**：来自 `/specs/003-entry-binding-adapter/` 的设计文档  
**前置条件**：`plan.md`（必需）、`spec.md`（必需）、`research.md`、`data-model.md`、`contracts/`、`quickstart.md`

**测试**：必需（宪章要求 TDD；每个新增/变更行为必须有回归测试）。先写失败测试（红灯），再实现（绿灯），最后回归验证。

**组织方式**：按用户故事分组，使每个故事都能独立实现和测试。

## 格式：`[ID] [P?] [Story] 描述`

- **[P]**：可并行执行（不同文件，且无未完成依赖）
- **[Story]**：任务所属用户故事（`[US1]`、`[US2]`、`[US3]`）
- 每个任务都包含准确文件路径

## 路径约定

- 工作区根：`Cargo.toml`
- 入口库：`crates/gateway-entry/Cargo.toml`、`crates/gateway-entry/src/`
- 绑定模型库（权威语义）：`crates/egress-binding/src/`
- 测试：`crates/gateway-entry/tests/`

## 阶段 1：初始化（共享基础设施）

**目的**：建立 crate 依赖关系，为集成提供编译基础

- [X] T001 在 `crates/gateway-entry/Cargo.toml` 新增对 `crates/egress-binding` 的 workspace 依赖（path 依赖），保持现有依赖不变
- [X] T002 在 `crates/gateway-entry/src/lib.rs` 确认导出现有公共 API 不变，并预留适配入口导出位置（不改变行为）

---

## 阶段 2：基础能力（阻塞前置条件）

**目的**：建立类型适配骨架，使入口可消费统一绑定模型

**⚠️ 关键要求**：本阶段完成前，不能开始用户故事的行为改造

- [X] T003 在 `crates/gateway-entry/src/model.rs` 增加从 `egress_binding::EgressBinding` 到 `gateway_entry::model::EgressBinding` 的显式适配（映射 `EgressBinding.id`、`EgressBinding.kind`、`EgressBinding.endpoint`、`EgressBinding.enabled`，见 `data-model.md`）
- [X] T004 在 `crates/gateway-entry/src/model.rs` 增加基于统一绑定模型构造入口配置的便捷入口（保持 `GatewayEntryConfig.listen_addr`、`GatewayEntryConfig.max_connections` 语义，见 `data-model.md`），并在 `crates/gateway-entry/src/lib.rs` 导出
- [X] T005 运行 `cargo test -p gateway-entry` 确认现有基线在新增依赖/适配骨架后仍可编译通过

**检查点**：适配骨架就绪，可以开始用户故事实现

---

## 阶段 3：用户故事 1 - 网关入口使用统一的出口绑定定义（优先级：P1）🎯 MVP

**目标**：入口绑定校验/接入由 `egress-binding` 权威规则驱动，禁用或非法绑定被 Fail Closed 拒绝

**独立测试**：用 `egress-binding` 合法启用绑定构造入口配置可启动并转发；禁用/非法绑定被拒绝且错误字段可定位

### 用户故事 1 的测试（先写失败测试）⚠️

- [X] T006 [US1] 在 `crates/gateway-entry/tests/entry_lifecycle.rs` 编写“从 egress-binding 启用绑定适配后入口可启动”的集成测试（见 `data-model.md`：`EgressBinding.id`、`EgressBinding.kind`、`EgressBinding.endpoint`、`EgressBinding.enabled`、`GatewayEntryConfig.listen_addr`）
- [X] T007 [US1] 在 `crates/gateway-entry/tests/entry_lifecycle.rs` 编写“禁用绑定被拒绝（Fail Closed）”回归测试（见 `data-model.md`：`EgressBinding.enabled`、`GatewayEntryConfig.egress`）
- [X] T008 [US1] 在 `crates/gateway-entry/tests/entry_lifecycle.rs` 编写“非法绑定错误字段映射为 egress.id/egress.endpoint”回归测试（见 `data-model.md`：`EgressBinding.id`、`EgressBinding.endpoint`）

### 用户故事 1 的实现

- [X] T009 [US1] 在 `crates/gateway-entry/src/validate.rs` 将出口绑定校验委托给 `egress-binding`，并将错误映射为 `EntryError::InvalidConfig`（字段映射到 `egress.id`/`egress.endpoint`，见 `data-model.md`：`EgressBinding.id`、`EgressBinding.endpoint`、`EgressBinding.enabled`）
- [X] T010 [US1] 在 `crates/gateway-entry/src/model.rs`/`crates/gateway-entry/src/lib.rs` 完善适配与导出，确保禁用绑定（`EgressBinding.enabled=false`）在入口接入时被明确拒绝（Fail Closed）
- [X] T011 [US1] 运行 `cargo test -p gateway-entry --test entry_lifecycle` 修复到绿灯

**检查点**：用户故事 1 应可独立运行并通过测试

---

## 阶段 4：用户故事 2 - 现有入口行为保持不变（优先级：P2）

**目标**：既有转发/Fail Closed/生命周期行为零回归

**独立测试**：既有 gateway-entry 测试全部通过

### 用户故事 2 的测试（回归验证）⚠️

- [X] T012 [US2] 运行 `cargo test -p gateway-entry --test entry_forwarding` 验证既有 CONNECT/HTTP 转发、并发、Fail Closed 行为不回归（覆盖 `GatewayEntryConfig.egress` 绑定路径）
- [X] T013 [US2] 运行 `cargo test -p gateway-entry` 全量验证入口库既有单元/集成测试不回归（覆盖 `GatewayEntryConfig.listen_addr`、`GatewayEntryConfig.max_connections` 既有约束）

### 用户故事 2 的实现

- [X] T014 [US2] 若回归测试暴露兼容问题，在 `crates/gateway-entry/src/validate.rs` 或 `crates/gateway-entry/src/model.rs` 做最小兼容修复（不改变 FR-004 行为）

**检查点**：用户故事 1 与 2 都应可独立工作

---

## 阶段 5：用户故事 3 - 绑定语义变更只需维护一处（优先级：P3）

**目标**：确认绑定校验权威来源唯一，入口不再维护冲突校验逻辑

**独立测试**：入口校验委托到 egress-binding；新增回归用例证明统一规则生效

### 用户故事 3 的测试（先写失败测试/回归）⚠️

- [X] T015 [US3] 在 `crates/gateway-entry/tests/entry_lifecycle.rs` 补充一条与 egress-binding 规则一致的回归用例（如嵌入凭据端点被拒绝且不回显凭据），引用 `data-model.md`：`EgressBinding.endpoint`

### 用户故事 3 的实现

- [X] T016 [US3] 在 `crates/gateway-entry/src/validate.rs` 移除重复的端点校验逻辑，仅保留入口自身字段（`GatewayEntryConfig.listen_addr`、`GatewayEntryConfig.max_connections`）校验与错误映射（见 `data-model.md`：`GatewayEntryConfig.listen_addr`、`GatewayEntryConfig.max_connections`、`GatewayEntryConfig.egress`）
- [X] T017 [US3] 运行 `cargo test -p gateway-entry -p egress-binding` 确认两库契约一致

**检查点**：所有用户故事应可独立运行

---

## 阶段 6：完善与横切关注点

**目的**：全工作区回归与收尾

- [X] T018 [P] 对照 `specs/003-entry-binding-adapter/quickstart.md` 核对验收命令与预期
- [X] T019 运行 `cargo test` 完成全工作区回归（含 `proxy-access`），确认零回归

---

## 依赖关系与执行顺序

### 阶段依赖

- **初始化（阶段 1）**：无依赖，可立即开始
- **基础能力（阶段 2）**：依赖阶段 1，阻塞用户故事
- **用户故事（阶段 3+）**：依赖阶段 2；US2/US3 依赖 US1 的集成改动
- **完善（阶段 6）**：依赖所有计划交付故事完成

### 用户故事依赖

- **用户故事 1（P1）**：基础能力后可开始，MVP
- **用户故事 2（P2）**：依赖 US1，验证无回归
- **用户故事 3（P3）**：依赖 US1，收敛单一权威来源

### 每个用户故事内部

- 先写测试并确认失败（红灯）
- 再做最小实现到绿灯
- 最后回归验证

### 并行机会

- T006/T007/T008 为同一测试文件内用例，建议顺序编写（避免冲突）
- T018 可在 T017 后并行准备

## 并行示例：用户故事 1

```bash
# 顺序编写用户故事 1 的失败测试（同文件）：
Task: "在 crates/gateway-entry/tests/entry_lifecycle.rs 编写从 egress-binding 启用绑定适配后入口可启动的集成测试"
Task: "在 crates/gateway-entry/tests/entry_lifecycle.rs 编写禁用绑定被拒绝（Fail Closed）回归测试"
Task: "在 crates/gateway-entry/tests/entry_lifecycle.rs 编写非法绑定错误字段映射为 egress.id/egress.endpoint 回归测试"
```

## 实施策略

### MVP 优先（仅用户故事 1）

1. 完成阶段 1：初始化
2. 完成阶段 2：基础能力
3. 完成阶段 3：用户故事 1
4. **暂停并验证**：运行 `cargo test -p gateway-entry --test entry_lifecycle`
5. 确认统一绑定可驱动入口且禁用/非法被拒绝

### 增量交付

1. 初始化 + 基础能力 → 依赖与适配骨架就绪
2. 加入 US1 → 独立验证（MVP）
3. 加入 US2 → 全量回归无破坏
4. 加入 US3 → 去重校验逻辑，锁定单一权威来源
5. 每步都保持可回滚、可测试

## 备注

- 所有任务遵循 `- [ ] T### [P?] [US?] ...` 格式
- 任何实现任务涉及受约束字段时已引用 `data-model.md` 的 `Entity.field`
- 本期不改 `proxy.rs` 数据面，不引入多出口/Domain 策略/轮换
