# 任务：出口绑定配置模型

**输入**：来自 `/specs/002-egress-binding-config/` 的设计文档  
**前置条件**：`plan.md`（必需）、`spec.md`（必需）、`research.md`、`data-model.md`、`contracts/`、`quickstart.md`

**测试**：必需（宪章要求 TDD；每个新增行为必须有回归测试）。每个故事先写失败测试（红灯），再实现（绿灯），最后重构。

**组织方式**：按用户故事分组，使每个故事都能独立实现和测试。

## 格式：`[ID] [P?] [Story] 描述`

- **[P]**：可并行执行（不同文件，且无未完成依赖）
- **[Story]**：任务所属用户故事（`[US1]`、`[US2]`、`[US3]`）
- 每个任务都包含准确文件路径

## 路径约定

- 工作区根：`Cargo.toml`
- 功能库：`crates/egress-binding/Cargo.toml`、`crates/egress-binding/src/`
- 测试：`crates/egress-binding/tests/`

## 阶段 1：初始化（共享基础设施）

**目的**：创建 `egress-binding` 独立库骨架并接入 workspace

- [X] T001 更新 `Cargo.toml` workspace members 并创建 `crates/egress-binding/Cargo.toml`、`crates/egress-binding/src/lib.rs` 骨架（按 plan.md）
- [X] T002 在 `crates/egress-binding/Cargo.toml` 配置依赖（`thiserror`、`url`）并在 `crates/egress-binding/src/lib.rs` 声明模块（`model`、`error`、`validate`、`resolver`）

---

## 阶段 2：基础能力（阻塞前置条件）

**目的**：建立共享模型与错误类型；完成前不得开始用户故事

**⚠️ 关键要求**：本阶段完成前，不能开始任何用户故事的实现

- [X] T003 在 `crates/egress-binding/src/model.rs` 定义 `EgressBinding`、`EgressKind`、`EgressBindingsConfig` 并导出（见 `data-model.md`：`EgressBinding.id`、`EgressBinding.kind`、`EgressBinding.endpoint`、`EgressBinding.enabled`、`EgressBindingsConfig.bindings`）
- [X] T004 [P] 在 `crates/egress-binding/src/error.rs` 定义 `BindingConfigError`、`BindingSelectionError` 并导出（对齐 `contracts/egress-binding-api.md` C-004/C-005/C-007）
- [X] T005 在 `crates/egress-binding/src/lib.rs` 导出公共 API（`EgressBinding`、`EgressKind`、`EgressBindingsConfig`、`BindingResolver`、错误类型）并确认 `cargo test -p egress-binding` 可编译空测试

**检查点**：基础能力已就绪，可以开始用户故事实现

---

## 阶段 3：用户故事 1 - 定义并校验出口绑定配置（优先级：P1）🎯 MVP

**目标**：提供可校验的出口绑定配置模型，拒绝非法配置并给出可定位错误

**独立测试**：构造合法/非法/重复 id/嵌入凭据配置并调用校验；仅 US1 也可作为独立模型库交付

### 用户故事 1 的测试（先写失败测试）⚠️

- [X] T006 [P] [US1] 在 `crates/egress-binding/tests/config_validation.rs` 编写合法单绑定/多绑定校验通过的失败测试（见 `data-model.md`：`EgressBinding.id`、`EgressBinding.kind`、`EgressBinding.endpoint`、`EgressBinding.enabled`、`EgressBindingsConfig.bindings`）
- [X] T007 [US1] 在 `crates/egress-binding/tests/config_validation.rs` 编写非法配置回归测试（空/空白 id、空 endpoint、非法 URL、缺端口、非 http scheme、嵌入凭据、重复 id），断言错误可定位（见 `data-model.md`：`EgressBinding.id`、`EgressBinding.endpoint`）

### 用户故事 1 的实现

- [X] T008 [US1] 在 `crates/egress-binding/src/validate.rs` 实现 `EgressBindingsConfig` 校验逻辑（见 `data-model.md`：`EgressBinding.id`、`EgressBinding.kind`、`EgressBinding.endpoint`、`EgressBinding.enabled`、`EgressBindingsConfig.bindings`；对齐 `contracts/egress-binding-api.md` C-003/C-004/C-007）
- [X] T009 [US1] 在 `crates/egress-binding/src/model.rs` 为 `EgressBindingsConfig` 暴露校验入口并在 `crates/egress-binding/src/lib.rs` 导出（对齐 `contracts/egress-binding-api.md` C-002/C-003）
- [X] T010 [US1] 运行 `cargo test -p egress-binding --test config_validation` 修复到绿灯，并确认错误不回显嵌入凭据

**检查点**：用户故事 1 应可独立运行并通过测试

---

## 阶段 4：用户故事 2 - 按绑定标识选择出口（优先级：P2）

**目标**：按 `id` 解析启用绑定；不存在/禁用时明确失败且不回退

**独立测试**：构造包含启用与禁用绑定的配置；按 id 选择命中/不存在/禁用三种情况

### 用户故事 2 的测试（先写失败测试）⚠️

- [X] T011 [P] [US2] 在 `crates/egress-binding/tests/binding_selection.rs` 编写按 id 选择启用绑定的失败测试（见 `data-model.md`：`EgressBinding.id`、`EgressBinding.enabled`、`EgressBindingsConfig.bindings`）
- [X] T012 [US2] 在 `crates/egress-binding/tests/binding_selection.rs` 编写不存在/禁用绑定 Fail Closed 回归测试（见 `data-model.md`：`EgressBinding.id`、`EgressBinding.enabled`；对齐 `contracts/egress-binding-api.md` C-005/C-006）

### 用户故事 2 的实现

- [X] T013 [US2] 在 `crates/egress-binding/src/resolver.rs` 定义 `BindingResolver` trait 并为 `EgressBindingsConfig` 实现按 id 选择（见 `data-model.md`：`EgressBinding.id`、`EgressBinding.enabled`、`EgressBindingsConfig.bindings`；对齐 `contracts/egress-binding-api.md` C-005/C-006/C-008）
- [X] T014 [US2] 在 `crates/egress-binding/src/lib.rs` 导出 `BindingResolver` 并运行 `cargo test -p egress-binding --test binding_selection` 修复到绿灯

**检查点**：用户故事 1 与 2 都应可独立运行并通过测试

---

## 阶段 5：用户故事 3 - 为多出口与轮换保留扩展空间（优先级：P3）

**目标**：证明多绑定配置可枚举且信息不丢失；保持模型可扩展

**独立测试**：加载含多个绑定的配置，枚举结果与输入一致；新增 kind 的扩展点不破坏现有字段语义（以现有测试保持绿灯验证）

### 用户故事 3 的测试（先写失败测试）⚠️

- [X] T015 [P] [US3] 在 `crates/egress-binding/tests/binding_selection.rs` 编写多绑定枚举/信息保持回归测试（见 `data-model.md`：`EgressBinding.id`、`EgressBinding.kind`、`EgressBinding.endpoint`、`EgressBinding.enabled`、`EgressBindingsConfig.bindings`）

### 用户故事 3 的实现

- [X] T016 [US3] 在 `crates/egress-binding/src/model.rs` 补充必要的只读访问/枚举能力（如 `bindings()` 或等价接口）并保持字段语义稳定（见 `data-model.md`：`EgressBindingsConfig.bindings`；对齐 `contracts/egress-binding-api.md` C-002）
- [X] T017 [US3] 运行 `cargo test -p egress-binding` 确认全部故事回归通过

**检查点**：所有用户故事都应可独立运行

---

## 阶段 6：完善与横切关注点

**目的**：收尾文档级验收与代码卫生

- [X] T018 [P] 对照 `specs/002-egress-binding-config/quickstart.md` 执行/核对最小验收命令并补齐必要的导出（`crates/egress-binding/src/lib.rs`）
- [X] T019 运行 `cargo test -p egress-binding` 与 `cargo test` 做工作区回归，确认无告警/无破坏既有 `gateway-entry`/`proxy-access`

---

## 依赖关系与执行顺序

### 阶段依赖

- **初始化（阶段 1）**：无依赖，可立即开始
- **基础能力（阶段 2）**：依赖阶段 1，阻塞所有用户故事
- **用户故事（阶段 3+）**：都依赖阶段 2；US2 依赖 US1 的模型/校验落地；US3 依赖 US1/US2 的基础能力
- **完善（阶段 6）**：依赖计划交付的用户故事完成

### 用户故事依赖

- **用户故事 1（P1）**：基础能力完成后即可开始，MVP
- **用户故事 2（P2）**：依赖 US1 的配置模型与校验
- **用户故事 3（P3）**：依赖 US1/US2，主要补充多绑定保持性回归

### 每个用户故事内部

- 先写测试并确认失败（红灯）
- 再做最小实现到绿灯
- 最后重构并保持回归通过

### 并行机会

- T004 可与 T003 并行（不同文件）
- T006/T007 为同一测试文件内的用例，建议顺序编写（先合法后非法回归）
- T011/T012 为同一测试文件内的用例，建议顺序编写
- T018 可在 T017 后与最终回归整理并行准备

## 并行示例：用户故事 1

```bash
# 顺序编写用户故事 1 的失败测试（同文件）：
Task: "在 crates/egress-binding/tests/config_validation.rs 编写合法配置通过的失败测试"
Task: "在 crates/egress-binding/tests/config_validation.rs 编写非法配置/重复 id 回归测试"
```

## 实施策略

### MVP 优先（仅用户故事 1）

1. 完成阶段 1：初始化
2. 完成阶段 2：基础能力
3. 完成阶段 3：用户故事 1
4. **暂停并验证**：独立运行 `cargo test -p egress-binding --test config_validation`
5. 作为可复用模型库先行交付

### 增量交付

1. 初始化 + 基础能力 → 骨架就绪
2. 加入 US1 → 独立验证（MVP）
3. 加入 US2 → 独立验证（按 id 选择）
4. 加入 US3 → 独立验证（多绑定保持性）
5. 每个故事都带来增量价值且不破坏前一故事

## 备注

- 所有任务遵循 `- [ ] T### [P?] [US?] ...` 格式
- 任何实现任务涉及受约束字段时已引用 `data-model.md` 的 `Entity.field`
- 本期不接线 `gateway-entry`；不引入网络连接/持久化格式
