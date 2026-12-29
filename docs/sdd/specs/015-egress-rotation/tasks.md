# 任务：出口轮换

**输入**：来自 `/specs/015-egress-rotation/` 的设计文档  
**前置条件**：`plan.md`（必需）、`spec.md`（必需）、`research.md`、`data-model.md`、`contracts/`、`quickstart.md`

**测试**：必需（宪章要求 TDD/回归保障；FR-006 要求回归测试）。先写失败/回归测试，再实现，最后回归。

**组织方式**：按用户故事分组，使每个故事都能独立实现和测试。

## 格式：`[ID] [P?] [Story] 描述`

- **[P]**：可并行执行（不同文件，且无未完成依赖）
- **[Story]**：任务所属用户故事（`[US1]`、`[US2]`、`[US3]`）
- 每个任务都包含准确文件路径

## 路径约定

- 新 crate：`crates/egress-rotation/src/`
- 测试：`crates/egress-rotation/tests/`
- workspace：`Cargo.toml`

## 阶段 1：初始化（共享基础设施）

**目的**：创建独立 crate

- [x] T001 创建 `crates/egress-rotation/Cargo.toml`、`crates/egress-rotation/src/lib.rs` 并在 `Cargo.toml` 注册 workspace 成员
- [x] T002 运行 `cargo test -p egress-rotation` 建立空 crate 基线

---

## 阶段 2：基础能力（阻塞前置条件）

**目的**：建立模型与策略接口

- [x] T003 在 `crates/egress-rotation/src/model.rs`、`crates/egress-rotation/src/policy.rs`、`crates/egress-rotation/src/lib.rs` 定义并导出 `RotationPool`/`RotationDecision`/`RotationPolicy`（见 `data-model.md`：`RotationPool.candidates`、`RotationDecision.selected_id`、`RotationDecision.index`、`RotationPolicy.select(&self, pool: &RotationPool)`）

**检查点**：可开始用户故事测试

---

## 阶段 3：用户故事 1 - 按策略轮换出口（优先级：P1）🎯 MVP

**目标**：多候选按 round-robin 轮换

**独立测试**：连续选择按顺序循环

### 用户故事 1 的测试（先写失败测试）⚠️

- [x] T004 [US1] 在 `crates/egress-rotation/tests/rotation.rs` 编写 round-robin 轮换与单候选的回归测试（见 `data-model.md`：`RotationPool.candidates`、`RotationDecision.selected_id`）

### 用户故事 1 的实现

- [x] T005 [US1] 在 `crates/egress-rotation/src/policy.rs` 实现 `RoundRobinRotation`（见 `data-model.md`：`RotationPolicy.select(&self, pool: &RotationPool)`、`RotationDecision.index`）
- [x] T006 [US1] 运行 `cargo test -p egress-rotation --test rotation` 修复到绿灯

**检查点**：US1 可独立通过

---

## 阶段 4：用户故事 2 - 轮换时保持安全边界（优先级：P2）

**目标**：空池 Fail Closed

**独立测试**：空池返回错误

### 用户故事 2 的测试（先写失败测试）⚠️

- [x] T007 [US2] 在 `crates/egress-rotation/tests/rotation.rs` 编写空候选池 Fail Closed 的回归测试（见 `data-model.md`：`RotationPool.candidates`）

### 用户故事 2 的实现

- [x] T008 [US2] 在 `crates/egress-rotation/src/policy.rs` 完善空池错误路径（Fail Closed，明确原因；见 `data-model.md`：`RotationPool.candidates`）
- [x] T009 [US2] 运行 `cargo test -p egress-rotation --test rotation` 修复到绿灯

**检查点**：US1 与 US2 可独立运行

---

## 阶段 5：用户故事 3 - 轮换策略可替换（优先级：P3）

**目标**：策略接口可替换

**独立测试**：自定义策略可被调用

### 用户故事 3 的测试（先写失败测试）⚠️

- [x] T010 [US3] 在 `crates/egress-rotation/tests/rotation.rs` 编写自定义 `RotationPolicy` 替换的回归测试（见 `data-model.md`：`RotationPolicy.select(&self, pool: &RotationPool)`）

### 用户故事 3 的实现

- [x] T011 [US3] 在 `crates/egress-rotation/src/policy.rs`、`crates/egress-rotation/src/lib.rs` 校正 trait 导出与边界（见 `data-model.md`：`RotationPolicy.select(&self, pool: &RotationPool)`）
- [x] T012 [US3] 运行 `cargo test -p egress-rotation --test rotation` 修复到绿灯

**检查点**：所有用户故事可独立工作

---

## 阶段 6：完善与横切关注点

**目的**：全量回归

- [x] T013 [P] 对照 `specs/015-egress-rotation/quickstart.md` 核对验收命令与范围说明
- [x] T014 运行 `cargo test -p egress-rotation` 与 `cargo test` 完成全工作区回归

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
3. **暂停并验证**：`cargo test -p egress-rotation --test rotation`

### 增量交付

1. crate 与模型就绪
2. US1：round-robin 轮换
3. US2：空池 Fail Closed
4. US3：可替换策略
5. 全工作区回归

## 备注

- 所有任务遵循 `- [ ] T### [P?] [US?] ...` 格式
- 受约束字段已引用 `data-model.md` 的 `Entity.field`
- 本期不自动接入转发路径，不含时间/配额复杂策略
