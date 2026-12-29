# 任务：出口审计

**输入**：来自 `/specs/011-egress-audit/` 的设计文档  
**前置条件**：`plan.md`（必需）、`spec.md`（必需）、`research.md`、`data-model.md`、`contracts/`、`quickstart.md`

**测试**：必需（宪章要求 TDD/回归保障；FR-007 要求审计回归测试）。先写失败/回归测试，再实现，最后回归。

**组织方式**：按用户故事分组，使每个故事都能独立实现和测试。

## 格式：`[ID] [P?] [Story] 描述`

- **[P]**：可并行执行（不同文件，且无未完成依赖）
- **[Story]**：任务所属用户故事（`[US1]`、`[US2]`、`[US3]`）
- 每个任务都包含准确文件路径

## 路径约定

- 入口库：`crates/gateway-entry/src/`
- 测试：`crates/gateway-entry/tests/`

## 阶段 1：初始化（共享基础设施）

**目的**：确认基线

- [x] T001 确认 `crates/gateway-entry/src/proxy.rs` 与 `crates/gateway-entry/src/entry.rs` 的策略决策点，并运行 `cargo test -p gateway-entry` 建立基线

---

## 阶段 2：基础能力（阻塞前置条件）

**目的**：建立审计模型与存储接口

- [x] T002 在 `crates/gateway-entry/src/audit.rs` 与 `crates/gateway-entry/src/lib.rs` 新增并导出 `EgressAuditRecord`/`AuditOutcome`/`AuditSink`/`InMemoryAuditStore`（见 `data-model.md`：`EgressAuditRecord.ts_ms`、`EgressAuditRecord.domain`、`EgressAuditRecord.outcome`、`EgressAuditRecord.reason`、`EgressAuditRecord.egress_id`、`AuditStore.capacity`）
- [x] T003 在 `crates/gateway-entry/src/entry.rs` 为 `GatewayEntry` 增加可选审计 sink 注入（默认无审计，保持兼容）

**检查点**：可开始用户故事测试

---

## 阶段 3：用户故事 1 - 记录策略执行结果（优先级：P1）🎯 MVP

**目标**：放行/拒绝/失败都记录审计

**独立测试**：放行、allowlist 拒绝、连接失败各产生正确记录

### 用户故事 1 的测试（先写失败测试）⚠️

- [x] T004 [US1] 在 `crates/gateway-entry/tests/audit.rs` 编写放行请求产生 `allowed` 审计记录的回归测试（见 `data-model.md`：`EgressAuditRecord.outcome`、`EgressAuditRecord.egress_id`）
- [x] T005 [US1] 在 `crates/gateway-entry/tests/audit.rs` 编写白名单拒绝与连接失败产生 `denied`/`failed` 审计记录的回归测试（见 `data-model.md`：`EgressAuditRecord.outcome`、`EgressAuditRecord.reason`、`EgressAuditRecord.domain`）

### 用户故事 1 的实现

- [x] T006 [US1] 在 `crates/gateway-entry/src/proxy.rs` 与 `crates/gateway-entry/src/entry.rs` 接入审计记录点（allowlist 拒绝、策略拒绝、连接失败、放行；见 `data-model.md`：`EgressAuditRecord.outcome`、`EgressAuditRecord.egress_id`）
- [x] T007 [US1] 运行 `cargo test -p gateway-entry --test audit` 修复到绿灯

**检查点**：US1 可独立通过

---

## 阶段 4：用户故事 2 - 审计记录不泄露敏感信息（优先级：P2）

**目标**：记录不含凭据/敏感载荷

**独立测试**：审计记录中无密码/Authorization/Cookie 原始值

### 用户故事 2 的测试（先写失败测试）⚠️

- [x] T008 [US2] 在 `crates/gateway-entry/tests/audit.rs` 编写审计记录不包含凭据与敏感头原始值的回归测试（见 `data-model.md`：`EgressAuditRecord.reason`）

### 用户故事 2 的实现

- [x] T009 [US2] 在 `crates/gateway-entry/src/proxy.rs` 与 `crates/gateway-entry/src/audit.rs` 校正记录内容，确保仅写入非敏感摘要（见 `data-model.md`：`EgressAuditRecord.reason`、`EgressAuditRecord.domain`）
- [x] T010 [US2] 运行 `cargo test -p gateway-entry --test audit` 修复到绿灯

**检查点**：US1 与 US2 可独立运行

---

## 阶段 5：用户故事 3 - 审计记录可查询（优先级：P3）

**目标**：可读取最近记录，超限淘汰最旧

**独立测试**：snapshot 返回记录；超限后保留最近 N 条

### 用户故事 3 的测试（先写失败测试）⚠️

- [x] T011 [US3] 在 `crates/gateway-entry/tests/audit.rs` 编写有界存储超限淘汰与快照查询的回归测试（见 `data-model.md`：`AuditStore.capacity`、`AuditStore.records`）

### 用户故事 3 的实现

- [x] T012 [US3] 在 `crates/gateway-entry/src/audit.rs` 实现有界淘汰与 `snapshot` 查询（见 `data-model.md`：`AuditStore.capacity`）
- [x] T013 [US3] 运行 `cargo test -p gateway-entry --test audit` 修复到绿灯

**检查点**：所有用户故事可独立工作

---

## 阶段 6：完善与横切关注点

**目的**：全量回归

- [x] T014 [P] 对照 `specs/011-egress-audit/quickstart.md` 核对验收命令与范围说明
- [x] T015 运行 `cargo test -p gateway-entry` 与 `cargo test` 完成全工作区回归

---

## 依赖关系与执行顺序

### 阶段依赖

- **初始化（阶段 1）**：无依赖
- **基础能力（阶段 2）**：依赖阶段 1
- **US1（阶段 3）**：依赖阶段 2（MVP）
- **US2（阶段 4）**：依赖 US1
- **US3（阶段 5）**：依赖阶段 2，可与 US2 并行但建议在 US1 后
- **完善（阶段 6）**：依赖所有故事完成

### 用户故事依赖

- **US1（P1）**：MVP
- **US2（P2）**：脱敏
- **US3（P3）**：有界查询

### 并行机会

- T014 可在测试稳定后并行核对
- US2/US3 实现文件部分不同，但测试同文件建议顺序

## 实施策略

### MVP 优先（仅用户故事 1）

1. 完成阶段 1-2
2. 完成 US1（T004-T007）
3. **暂停并验证**：`cargo test -p gateway-entry --test audit`

### 增量交付

1. 审计模型与 sink 就绪
2. US1：放行/拒绝/失败记录
3. US2：脱敏校正
4. US3：有界查询
5. 全工作区回归

## 备注

- 所有任务遵循 `- [ ] T### [P?] [US?] ...` 格式
- 受约束字段已引用 `data-model.md` 的 `Entity.field`
- 本期不覆盖持久化/远程日志/UI
