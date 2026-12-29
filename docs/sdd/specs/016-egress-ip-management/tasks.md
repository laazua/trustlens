# 任务：出口 IP 管理

**输入**：来自 `/specs/016-egress-ip-management/` 的设计文档  
**前置条件**：`plan.md`（必需）、`spec.md`（必需）、`research.md`、`data-model.md`、`contracts/`、`quickstart.md`

**测试**：必需（宪章要求 TDD/回归保障；FR-007 要求回归测试）。先写失败/回归测试，再实现，最后回归。

**组织方式**：按用户故事分组，使每个故事都能独立实现和测试。

## 格式：`[ID] [P?] [Story] 描述`

- **[P]**：可并行执行（不同文件，且无未完成依赖）
- **[Story]**：任务所属用户故事（`[US1]`、`[US2]`、`[US3]`）
- 每个任务都包含准确文件路径

## 路径约定

- 目标库：`crates/egress-binding/src/`
- 测试：`crates/egress-binding/tests/`

## 阶段 1：初始化（共享基础设施）

**目的**：确认基线

- [x] T001 运行 `cargo test -p egress-binding` 确认变更前基线通过

---

## 阶段 2：基础能力（阻塞前置条件）

**目的**：建立节点记录模型与注册表骨架

- [x] T002 在 `crates/egress-binding/src/registry.rs`、`crates/egress-binding/src/error.rs`、`crates/egress-binding/src/lib.rs` 定义并导出 `NodeRecord`/`NodeStatus`/`EgressNodeRegistry` 及错误类型（见 `data-model.md`：`NodeRecord.id`、`NodeRecord.endpoint`、`NodeRecord.egress_ip`、`NodeRecord.status`、`EgressNodeRegistry.register(record)`）
- [x] T003 运行 `cargo test -p egress-binding` 确认基础类型编译通过

**检查点**：可开始用户故事测试

---

## 阶段 3：用户故事 1 - 管理出口节点与 IP 信息（优先级：P1）🎯 MVP

**目标**：登记并查询节点记录

**独立测试**：登记合法节点后可按 id 查询且字段一致；可列出节点

### 用户故事 1 的测试（先写失败测试）⚠️

- [x] T004 [US1] 在 `crates/egress-binding/tests/registry.rs` 编写登记/查询/列表的回归测试（见 `data-model.md`：`NodeRecord.id`、`NodeRecord.endpoint`、`NodeRecord.egress_ip`、`NodeRecord.status`、`EgressNodeRegistry.get(id)`、`EgressNodeRegistry.list()`）

### 用户故事 1 的实现

- [x] T005 [US1] 在 `crates/egress-binding/src/registry.rs` 实现 `register/get/list` 最小逻辑（见 `data-model.md`：`EgressNodeRegistry.register(record)`、`EgressNodeRegistry.get(id)`、`EgressNodeRegistry.list()`）
- [x] T006 [US1] 运行 `cargo test -p egress-binding --test registry` 修复到绿灯

**检查点**：US1 可独立通过

---

## 阶段 4：用户故事 2 - 校验出口信息防止错误配置（优先级：P2）

**目标**：非法输入与重复 id Fail Closed

**独立测试**：空字段/非法 IP/重复 id 被拒绝

### 用户故事 2 的测试（先写失败测试）⚠️

- [x] T007 [US2] 在 `crates/egress-binding/tests/registry.rs` 编写空字段、非法 `NodeRecord.egress_ip`、重复 `NodeRecord.id` 拒绝的回归测试（见 `data-model.md`：`NodeRecord.id`、`NodeRecord.egress_ip`）

### 用户故事 2 的实现

- [x] T008 [US2] 在 `crates/egress-binding/src/registry.rs` 实现校验与重复拒绝（Fail Closed；见 `data-model.md`：`NodeRecord.id`、`NodeRecord.endpoint`、`NodeRecord.egress_ip`）
- [x] T009 [US2] 运行 `cargo test -p egress-binding --test registry` 修复到绿灯

**检查点**：US1 与 US2 可独立运行

---

## 阶段 5：用户故事 3 - 按标识查询与更新节点状态（优先级：P3）

**目标**：状态更新可见，不存在 id 明确报错

**独立测试**：set_status 后 get 反映新状态；不存在 id 报错

### 用户故事 3 的测试（先写失败测试）⚠️

- [x] T010 [US3] 在 `crates/egress-binding/tests/registry.rs` 编写状态更新与不存在 id 错误的回归测试（见 `data-model.md`：`NodeRecord.status`、`EgressNodeRegistry.set_status(id, status)`、`EgressNodeRegistry.get(id)`）

### 用户故事 3 的实现

- [x] T011 [US3] 在 `crates/egress-binding/src/registry.rs` 实现 `set_status` 与不存在错误路径（见 `data-model.md`：`NodeRecord.status`、`EgressNodeRegistry.set_status(id, status)`）
- [x] T012 [US3] 运行 `cargo test -p egress-binding --test registry` 修复到绿灯

**检查点**：所有用户故事可独立工作

---

## 阶段 6：完善与横切关注点

**目的**：全量回归

- [x] T013 [P] 对照 `specs/016-egress-ip-management/quickstart.md` 核对验收命令与范围说明
- [x] T014 运行 `cargo test -p egress-binding` 与 `cargo test` 完成全工作区回归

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
3. **暂停并验证**：`cargo test -p egress-binding --test registry`

### 增量交付

1. 模型与注册表骨架就绪
2. US1：登记/查询/列表
3. US2：校验与重复拒绝（Fail Closed）
4. US3：状态更新
5. 全工作区回归

## 备注

- 所有任务遵循 `- [ ] T### [P?] [US?] ...` 格式
- 受约束字段已引用 `data-model.md` 的 `Entity.field`
- 本期不接入转发路径，不含实测出口 IP 探测
