# 任务：出口白名单

**输入**：来自 `/specs/010-egress-allowlist/` 的设计文档  
**前置条件**：`plan.md`（必需）、`spec.md`（必需）、`research.md`、`data-model.md`、`contracts/`、`quickstart.md`

**测试**：必需（宪章要求 TDD/回归保障；FR-006 要求白名单回归测试）。先写失败/回归测试，再实现，最后回归。

**组织方式**：按用户故事分组，使每个故事都能独立实现和测试。

## 格式：`[ID] [P?] [Story] 描述`

- **[P]**：可并行执行（不同文件，且无未完成依赖）
- **[Story]**：任务所属用户故事（`[US1]`、`[US2]`、`[US3]`）
- 每个任务都包含准确文件路径

## 路径约定

- 策略库：`crates/domain-egress-policy/src/`、`crates/domain-egress-policy/tests/`
- 入口库：`crates/gateway-entry/src/`、`crates/gateway-entry/tests/`

## 阶段 1：初始化（共享基础设施）

**目的**：确认基线与落点

- [x] T001 确认 `crates/domain-egress-policy/src/lib.rs` 与 `crates/gateway-entry/src/proxy.rs` 的现有域名匹配/转发接入点，并运行 `cargo test -p domain-egress-policy -p gateway-entry` 建立基线

---

## 阶段 2：基础能力（阻塞前置条件）

**目的**：建立 allowlist 模型与导出

- [x] T002 在 `crates/domain-egress-policy/src/allowlist.rs` 与 `crates/domain-egress-policy/src/lib.rs` 新增并导出 `TargetAllowlist`/`AllowlistRule`/`AllowlistDecision` 基础模型（见 `data-model.md`：`TargetAllowlist.rules`、`AllowlistRule.pattern`、`AllowlistDecision.allowed`、`AllowlistDecision.matched_pattern`、`AllowlistDecision.reason`）
- [x] T003 [P] 在 `crates/gateway-entry/src/model.rs` 为 `RoutedGatewayEntryConfig` 增加 `allowlist` 字段与默认值（见 `data-model.md`：`RoutedGatewayEntryConfig.allowlist`）

**检查点**：可开始用户故事测试

---

## 阶段 3：用户故事 1 - 仅允许访问白名单目标（优先级：P1）🎯 MVP

**目标**：命中白名单可转发，未命中拒绝且不转发

**独立测试**：允许目标成功；未允许目标 403 且目标侧无命中

### 用户故事 1 的测试（先写失败测试）⚠️

- [x] T004 [P] [US1] 在 `crates/domain-egress-policy/tests/allowlist.rs` 编写精确/`*.example.com` 命中与未命中拒绝的单元测试（见 `data-model.md`：`AllowlistRule.pattern`、`AllowlistDecision.allowed`、`AllowlistDecision.matched_pattern`）
- [x] T005 [P] [US1] 在 `crates/gateway-entry/tests/allowlist.rs` 编写白名单命中转发与未命中 403 且目标无命中的集成测试（见 `data-model.md`：`RoutedGatewayEntryConfig.allowlist`、`TargetAllowlist.rules`）

### 用户故事 1 的实现

- [x] T006 [US1] 在 `crates/domain-egress-policy/src/allowlist.rs` 实现 allowlist 校验与匹配逻辑（精确/后缀通配，复用规范化；见 `data-model.md`：`AllowlistRule.pattern`、`TargetAllowlist.rules`、`AllowlistDecision.reason`）
- [x] T007 [US1] 在 `crates/gateway-entry/src/validate.rs` 与 `crates/gateway-entry/src/proxy.rs` 接入 allowlist 校验与转发前判定（未命中拒绝不连接上游；见 `data-model.md`：`RoutedGatewayEntryConfig.allowlist`、`AllowlistDecision.allowed`）
- [x] T008 [US1] 运行 `cargo test -p domain-egress-policy --test allowlist` 与 `cargo test -p gateway-entry --test allowlist` 修复到绿灯

**检查点**：US1 可独立通过

---

## 阶段 4：用户故事 2 - 白名单默认拒绝（优先级：P2）

**目标**：空白名单/未命中默认拒绝，域名规范化一致

**独立测试**：空白名单拒绝全部；大小写/末尾点域名按规范化匹配

### 用户故事 2 的测试（先写失败测试）⚠️

- [x] T009 [P] [US2] 在 `crates/domain-egress-policy/tests/allowlist.rs` 编写空白名单拒绝与大小写/末尾点规范化匹配测试（见 `data-model.md`：`TargetAllowlist.rules`、`AllowlistRule.pattern`）
- [x] T010 [P] [US2] 在 `crates/gateway-entry/tests/allowlist.rs` 编写未配置 allowlist 保持现有行为、已配置空 allowlist 拒绝的集成测试（见 `data-model.md`：`RoutedGatewayEntryConfig.allowlist`）

### 用户故事 2 的实现

- [x] T011 [US2] 在 `crates/domain-egress-policy/src/allowlist.rs` 与 `crates/gateway-entry/src/model.rs` 完善默认语义（`None` 不启用、`Some` 空规则拒绝；见 `data-model.md`：`RoutedGatewayEntryConfig.allowlist`、`TargetAllowlist.rules`）
- [x] T012 [US2] 运行 `cargo test -p domain-egress-policy --test allowlist` 与 `cargo test -p gateway-entry --test allowlist` 修复到绿灯

**检查点**：US1 与 US2 可独立运行

---

## 阶段 5：用户故事 3 - 白名单拒绝可定位（优先级：P3）

**目标**：拒绝错误可定位且不泄露敏感信息

**独立测试**：拒绝响应表明未被允许；不包含凭据

### 用户故事 3 的测试（先写失败测试）⚠️

- [x] T013 [US3] 在 `crates/gateway-entry/tests/allowlist.rs` 编写拒绝错误可定位且不泄露敏感信息的回归测试（见 `data-model.md`：`AllowlistDecision.reason`、`AllowlistDecision.allowed`）

### 用户故事 3 的实现

- [x] T014 [US3] 在 `crates/gateway-entry/src/proxy.rs` 校正白名单拒绝错误文案（明确、无凭据；见 `data-model.md`：`AllowlistDecision.reason`）
- [x] T015 [US3] 运行 `cargo test -p gateway-entry --test allowlist` 修复到绿灯

**检查点**：所有用户故事可独立工作

---

## 阶段 6：完善与横切关注点

**目的**：全量回归

- [x] T016 [P] 对照 `specs/010-egress-allowlist/quickstart.md` 核对验收命令与范围说明
- [x] T017 运行 `cargo test` 完成全工作区回归

---

## 依赖关系与执行顺序

### 阶段依赖

- **初始化（阶段 1）**：无依赖
- **基础能力（阶段 2）**：依赖阶段 1
- **US1（阶段 3）**：依赖阶段 2（MVP）
- **US2（阶段 4）**：依赖 US1
- **US3（阶段 5）**：依赖 US1
- **完善（阶段 6）**：依赖所有故事完成

### 用户故事依赖

- **US1（P1）**：MVP，先交付
- **US2（P2）**：默认拒绝/兼容语义
- **US3（P3）**：错误可定位

### 并行机会

- T003 与 T002 不同 crate 文件可并行
- T004 与 T005 不同 crate/文件可并行
- T009 与 T010 不同 crate/文件可并行

## 并行示例：用户故事 1

```bash
# 并行编写不同 crate 的测试：
Task: "在 crates/domain-egress-policy/tests/allowlist.rs 编写精确/通配命中与未命中拒绝的单元测试"
Task: "在 crates/gateway-entry/tests/allowlist.rs 编写白名单命中转发与未命中 403 且目标无命中的集成测试"
```

## 实施策略

### MVP 优先（仅用户故事 1）

1. 完成阶段 1-2
2. 完成 US1（T004-T008）
3. **暂停并验证**：allowlist 两组测试通过
4. 再补默认拒绝/兼容与错误文案

### 增量交付

1. 模型与配置字段就绪
2. US1：命中放行/未命中拒绝（MVP）
3. US2：空白名单与兼容语义
4. US3：错误可定位
5. 全工作区回归

## 备注

- 所有任务遵循 `- [ ] T### [P?] [US?] ...` 格式
- 受约束字段已引用 `data-model.md` 的 `Entity.field`
- 本期不覆盖 IP/CIDR/端口/路径白名单
