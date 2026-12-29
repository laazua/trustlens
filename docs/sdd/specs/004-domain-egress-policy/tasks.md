# 任务：按 Domain 绑定出口策略

**输入**：来自 `/specs/004-domain-egress-policy/` 的设计文档  
**前置条件**：`plan.md`（必需）、`spec.md`（必需）、`research.md`、`data-model.md`、`contracts/`、`quickstart.md`

**测试**：必需（宪章要求 TDD；每个新增行为必须有回归测试）。每个故事先写失败测试（红灯），再实现（绿灯），最后重构。

**组织方式**：按用户故事分组，使每个故事都能独立实现和测试。

## 格式：`[ID] [P?] [Story] 描述`

- **[P]**：可并行执行（不同文件，且无未完成依赖）
- **[Story]**：任务所属用户故事（`[US1]`、`[US2]`、`[US3]`）
- 每个任务都包含准确文件路径

## 路径约定

- 工作区根：`Cargo.toml`
- 功能库：`crates/domain-egress-policy/Cargo.toml`、`crates/domain-egress-policy/src/`
- 测试：`crates/domain-egress-policy/tests/`

## 阶段 1：初始化（共享基础设施）

**目的**：创建 `domain-egress-policy` 独立库骨架并接入 workspace

- [X] T001 更新 `Cargo.toml` workspace members 并创建 `crates/domain-egress-policy/Cargo.toml`、`crates/domain-egress-policy/src/lib.rs` 骨架（按 plan.md）
- [X] T002 在 `crates/domain-egress-policy/Cargo.toml` 配置依赖（`thiserror`）并在 `crates/domain-egress-policy/src/lib.rs` 声明模块（`model`、`error`、`validate`、`resolver`）

---

## 阶段 2：基础能力（阻塞前置条件）

**目的**：建立共享模型与错误类型；完成前不得开始用户故事

**⚠️ 关键要求**：本阶段完成前，不能开始任何用户故事的实现

- [X] T003 在 `crates/domain-egress-policy/src/model.rs` 定义 `DomainEgressRule`、`DomainEgressPolicy`、`EgressResolution`、`MatchKind`（见 `data-model.md`：`DomainEgressRule.id`、`DomainEgressRule.pattern`、`DomainEgressRule.egress_binding_id`、`DomainEgressPolicy.rules`、`DomainEgressPolicy.default_egress_binding_id`、`EgressResolution.egress_binding_id`、`EgressResolution.matched_rule_id`、`EgressResolution.match_kind`、`EgressResolution.matched_pattern`）
- [X] T004 [P] 在 `crates/domain-egress-policy/src/error.rs` 定义 `DomainPolicyConfigError`、`DomainResolutionError` 并导出（对齐 `contracts/domain-egress-policy-api.md` C-002/C-004/C-007）
- [X] T005 在 `crates/domain-egress-policy/src/lib.rs` 导出公共 API（模型、错误、`DomainPolicyResolver` trait）并确认 `cargo test -p domain-egress-policy` 可编译空测试

**检查点**：基础能力已就绪，可以开始用户故事实现

---

## 阶段 3：用户故事 1 - 为指定 Domain 绑定固定出口（优先级：P1）🎯 MVP

**目标**：按 Domain 精确/后缀规则解析出正确出口，结果确定且可重复

**独立测试**：两条规则解析两个 Domain 各自命中；重复解析结果一致

### 用户故事 1 的测试（先写失败测试）⚠️

- [X] T006 [US1] 在 `crates/domain-egress-policy/tests/policy_resolution.rs` 编写精确匹配与多规则隔离的失败测试（见 `data-model.md`：`DomainEgressRule.id`、`DomainEgressRule.pattern`、`DomainEgressRule.egress_binding_id`、`EgressResolution.egress_binding_id`、`EgressResolution.match_kind`）
- [X] T007 [US1] 在 `crates/domain-egress-policy/tests/policy_resolution.rs` 编写后缀通配与优先级（精确优先于后缀、最长后缀优先）的失败测试（见 `data-model.md`：`DomainEgressRule.pattern`、`EgressResolution.matched_rule_id`、`EgressResolution.matched_pattern`）

### 用户故事 1 的实现

- [X] T008 [US1] 在 `crates/domain-egress-policy/src/resolver.rs` 实现 `DomainPolicyResolver` trait 与确定性解析逻辑（见 `data-model.md`：`DomainEgressPolicy.rules`、`DomainEgressRule.pattern`、`DomainEgressRule.egress_binding_id`、`EgressResolution.match_kind`）
- [X] T009 [US1] 在 `crates/domain-egress-policy/src/validate.rs` 实现 Domain 规范化与基础模式校验（见 `data-model.md`：`DomainEgressRule.pattern`；支持大小写无关与末尾点规范化）
- [X] T010 [US1] 运行 `cargo test -p domain-egress-policy --test policy_resolution` 修复到绿灯

**检查点**：用户故事 1 应可独立运行并通过测试

---

## 阶段 4：用户故事 2 - 未命中策略时安全失败（优先级：P2）

**目标**：无命中时 Fail Closed；显式默认出口仅在无更具体规则时生效

**独立测试**：无命中无默认返回拒绝；有默认返回默认来源；非法 Domain 被拒绝

### 用户故事 2 的测试（先写失败测试）⚠️

- [X] T011 [US2] 在 `crates/domain-egress-policy/tests/policy_resolution.rs` 编写无命中 Fail Closed 与显式默认出口回归测试（见 `data-model.md`：`DomainEgressPolicy.default_egress_binding_id`、`EgressResolution.match_kind`）
- [X] T012 [US2] 在 `crates/domain-egress-policy/tests/policy_resolution.rs` 编写非法 Domain 输入拒绝回归测试（空值/含 scheme/含路径/含端口）（见 `data-model.md`：`DomainResolutionError`）

### 用户故事 2 的实现

- [X] T013 [US2] 在 `crates/domain-egress-policy/src/resolver.rs` 完善默认出口与 Fail Closed 分支（见 `data-model.md`：`DomainEgressPolicy.default_egress_binding_id`、`EgressResolution.egress_binding_id`、`EgressResolution.matched_rule_id`）
- [X] T014 [US2] 在 `crates/domain-egress-policy/src/validate.rs` 补齐非法 Domain 输入校验与错误返回（见 `data-model.md`：`DomainEgressRule.pattern`；对齐 `contracts/domain-egress-policy-api.md` C-004/C-006）
- [X] T015 [US2] 运行 `cargo test -p domain-egress-policy --test policy_resolution` 修复到绿灯

**检查点**：用户故事 1 与 2 都应可独立运行

---

## 阶段 5：用户故事 3 - 规则可管理且可解释（优先级：P3）

**目标**：策略配置可校验、冲突可定位、命中结果可解释

**独立测试**：重复 pattern/非法字段被拒绝；命中结果包含规则标识与匹配依据

### 用户故事 3 的测试（先写失败测试）⚠️

- [X] T016 [US3] 在 `crates/domain-egress-policy/tests/policy_validation.rs` 编写策略校验失败测试（空 id/pattern/egress_binding_id、非法 pattern、重复 pattern、非法默认出口）（见 `data-model.md`：`DomainEgressRule.id`、`DomainEgressRule.pattern`、`DomainEgressRule.egress_binding_id`、`DomainEgressPolicy.default_egress_binding_id`）
- [X] T017 [US3] 在 `crates/domain-egress-policy/tests/policy_validation.rs` 编写合法策略通过与可解释结果回归测试（见 `data-model.md`：`EgressResolution.matched_rule_id`、`EgressResolution.match_kind`、`EgressResolution.matched_pattern`）

### 用户故事 3 的实现

- [X] T018 [US3] 在 `crates/domain-egress-policy/src/validate.rs` 实现 `DomainEgressPolicy` 校验入口与冲突检测（见 `data-model.md`：`DomainEgressPolicy.rules`、`DomainEgressPolicy.default_egress_binding_id`、`DomainEgressRule.id`、`DomainEgressRule.pattern`、`DomainEgressRule.egress_binding_id`）
- [X] T019 [US3] 在 `crates/domain-egress-policy/src/model.rs` 暴露校验入口并在 `crates/domain-egress-policy/src/lib.rs` 导出（对齐 `contracts/domain-egress-policy-api.md` C-002/C-005）
- [X] T020 [US3] 运行 `cargo test -p domain-egress-policy` 修复到绿灯

**检查点**：所有用户故事应可独立运行

---

## 阶段 6：完善与横切关注点

**目的**：收尾验收与全工作区回归

- [X] T021 [P] 对照 `specs/004-domain-egress-policy/quickstart.md` 核对最小验收命令与导出
- [X] T022 运行 `cargo test -p domain-egress-policy` 与 `cargo test` 完成全工作区回归

---

## 依赖关系与执行顺序

### 阶段依赖

- **初始化（阶段 1）**：无依赖，可立即开始
- **基础能力（阶段 2）**：依赖阶段 1，阻塞所有用户故事
- **用户故事（阶段 3+）**：依赖阶段 2；US2/US3 复用 US1 的模型与解析基础
- **完善（阶段 6）**：依赖所有计划交付故事完成

### 用户故事依赖

- **用户故事 1（P1）**：基础能力后可开始，MVP
- **用户故事 2（P2）**：依赖 US1 解析骨架，补 Fail Closed/默认出口
- **用户故事 3（P3）**：依赖 US1/US2，补配置校验与可解释性回归

### 每个用户故事内部

- 先写测试并确认失败（红灯）
- 再做最小实现到绿灯
- 最后重构并保持回归通过

### 并行机会

- T004 可与 T003 并行（不同文件）
- T006/T007 同文件建议顺序编写
- T011/T012 同文件建议顺序编写
- T016/T017 同文件建议顺序编写

## 并行示例：用户故事 1

```bash
# 顺序编写用户故事 1 的失败测试（同文件）：
Task: "在 crates/domain-egress-policy/tests/policy_resolution.rs 编写精确匹配与多规则隔离的失败测试"
Task: "在 crates/domain-egress-policy/tests/policy_resolution.rs 编写后缀通配与优先级的失败测试"
```

## 实施策略

### MVP 优先（仅用户故事 1）

1. 完成阶段 1：初始化
2. 完成阶段 2：基础能力
3. 完成阶段 3：用户故事 1
4. **暂停并验证**：运行 `cargo test -p domain-egress-policy --test policy_resolution`
5. 先交付确定性 Domain 绑定解析

### 增量交付

1. 初始化 + 基础能力 → 骨架就绪
2. 加入 US1 → 独立验证（MVP）
3. 加入 US2 → Fail Closed/默认出口
4. 加入 US3 → 校验与可解释性
5. 最后全工作区回归

## 备注

- 所有任务遵循 `- [ ] T### [P?] [US?] ...` 格式
- 任何实现任务涉及受约束字段时已引用 `data-model.md` 的 `Entity.field`
- 本期不接入 `gateway-entry` 数据面，不做 DNS/网络连通检查

## Phase 7: Convergence

- [X] T023 在 `crates/domain-egress-policy/src/validate.rs` 与 `crates/domain-egress-policy/tests/policy_validation.rs` 增加重复 `DomainEgressRule.id` 的校验与回归测试（拒绝策略内重复规则 id 并返回可定位错误） per data-model.md:DomainEgressRule.id, FR-006 (missing)
