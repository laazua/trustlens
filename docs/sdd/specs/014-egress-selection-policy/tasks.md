# 任务：出口选择策略

**输入**：来自 `/specs/014-egress-selection-policy/` 的设计文档  
**前置条件**：`plan.md`（必需）、`spec.md`（必需）、`research.md`、`data-model.md`、`contracts/`、`quickstart.md`

**测试**：必需（宪章要求 TDD/回归保障；FR-007 要求回归测试）。先写失败/回归测试，再实现，最后回归。

**组织方式**：按用户故事分组，使每个故事都能独立实现和测试。

## 格式：`[ID] [P?] [Story] 描述`

- **[P]**：可并行执行（不同文件，且无未完成依赖）
- **[Story]**：任务所属用户故事（`[US1]`、`[US2]`、`[US3]`）
- 每个任务都包含准确文件路径

## 路径约定

- 策略库：`crates/domain-egress-policy/src/`
- 测试：`crates/domain-egress-policy/tests/`

## 阶段 1：初始化（共享基础设施）

**目的**：确认基线

- [x] T001 运行 `cargo test -p domain-egress-policy` 确认变更前基线通过

---

## 阶段 2：基础能力（阻塞前置条件）

**目的**：建立选择接口与数据模型

- [x] T002 在 `crates/domain-egress-policy/src/model.rs`、`crates/domain-egress-policy/src/lib.rs` 定义并导出 `SelectionRequest`/`SelectionResult`（见 `data-model.md`：`SelectionRequest.domain`、`SelectionResult.candidates`、`SelectionResult.matched_rule_id`、`SelectionResult.match_kind`）
- [x] T003 在 `crates/domain-egress-policy/src/selector.rs`、`crates/domain-egress-policy/src/lib.rs` 定义并导出 `EgressSelector` trait（见 `data-model.md`：`EgressSelector.select(&self, req: &SelectionRequest)`）
- [x] T004 运行 `cargo test -p domain-egress-policy` 确认基础类型编译通过

**检查点**：可开始用户故事测试

---

## 阶段 3：用户故事 1 - 按规则选择候选出口（优先级：P1）🎯 MVP

**目标**：按规则返回有序候选出口

**独立测试**：规则命中时返回确定的候选列表

### 用户故事 1 的测试（先写失败测试）⚠️

- [x] T005 [US1] 在 `crates/domain-egress-policy/tests/selection.rs` 编写规则命中返回有序候选的回归测试（见 `data-model.md`：`SelectionResult.candidates`、`SelectionResult.match_kind`）

### 用户故事 1 的实现

- [x] T006 [US1] 在 `crates/domain-egress-policy/src/selector.rs` 为 `DomainEgressPolicy` 实现 `EgressSelector`，基于现有匹配逻辑返回候选列表（见 `data-model.md`：`SelectionRequest.domain`、`SelectionResult.candidates`）
- [x] T007 [US1] 运行 `cargo test -p domain-egress-policy --test selection` 修复到绿灯

**检查点**：US1 可独立通过

---

## 阶段 4：用户故事 2 - 无可用候选时 Fail Closed（优先级：P2）

**目标**：无匹配/空候选时 Fail Closed

**独立测试**：无匹配返回错误；空候选被拒绝

### 用户故事 2 的测试（先写失败测试）⚠️

- [x] T008 [US2] 在 `crates/domain-egress-policy/tests/selection.rs` 编写无匹配与空候选 Fail Closed 的回归测试（见 `data-model.md`：`SelectionResult.candidates`）

### 用户故事 2 的实现

- [x] T009 [US2] 在 `crates/domain-egress-policy/src/selector.rs` 完善无匹配/空候选的 Fail Closed 错误路径（见 `data-model.md`：`SelectionResult.candidates`）
- [x] T010 [US2] 运行 `cargo test -p domain-egress-policy --test selection` 修复到绿灯

**检查点**：US1 与 US2 可独立运行

---

## 阶段 5：用户故事 3 - 为后续策略预留扩展接口（优先级：P3）

**目标**：选择器可替换

**独立测试**：自定义 selector 实现可被调用方使用

### 用户故事 3 的测试（先写失败测试）⚠️

- [x] T011 [US3] 在 `crates/domain-egress-policy/tests/selection.rs` 编写自定义 `EgressSelector` 替换实现的回归测试（见 `data-model.md`：`EgressSelector.select(&self, req: &SelectionRequest)`）

### 用户故事 3 的实现

- [x] T012 [US3] 在 `crates/domain-egress-policy/src/selector.rs` 校正 trait 边界与导出，确保外部可实现（见 `data-model.md`：`EgressSelector.select(&self, req: &SelectionRequest)`）
- [x] T013 [US3] 运行 `cargo test -p domain-egress-policy --test selection` 修复到绿灯

**检查点**：所有用户故事可独立工作

---

## 阶段 6：完善与横切关注点

**目的**：全量回归

- [x] T014 [P] 对照 `specs/014-egress-selection-policy/quickstart.md` 核对验收命令与范围说明
- [x] T015 运行 `cargo test -p domain-egress-policy` 与 `cargo test` 完成全工作区回归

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

- T014 可在测试稳定后并行核对

## 实施策略

### MVP 优先（仅用户故事 1）

1. 完成阶段 1-2
2. 完成 US1（T005-T007）
3. **暂停并验证**：`cargo test -p domain-egress-policy --test selection`

### 增量交付

1. 接口与模型就绪
2. US1：规则命中返回候选
3. US2：Fail Closed
4. US3：可替换 selector
5. 全工作区回归

## 备注

- 所有任务遵循 `- [ ] T### [P?] [US?] ...` 格式
- 受约束字段已引用 `data-model.md` 的 `Entity.field`
- 本期不实现自动分配/成本/探测评分
