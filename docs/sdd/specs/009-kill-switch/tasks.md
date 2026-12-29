# 任务：Kill Switch（断连阻断）

**输入**：来自 `/specs/009-kill-switch/` 的设计文档  
**前置条件**：`plan.md`（必需）、`spec.md`（必需）、`research.md`、`data-model.md`、`contracts/`、`quickstart.md`

**测试**：必需（宪章要求 TDD/回归保障；FR-006 要求 Kill Switch 回归测试）。先写失败/回归测试，再做必要最小加固，最后回归。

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

- [x] T001 确认 `crates/gateway-entry/src/proxy.rs` 与 `crates/gateway-entry/src/entry.rs` 当前失败路径无直连回退，并运行 `cargo test -p gateway-entry` 建立基线

---

## 阶段 2：基础能力（阻塞前置条件）

**目的**：明确 Kill Switch 默认安全边界

- [x] T002 在 `crates/gateway-entry/src/model.rs`/`crates/gateway-entry/src/proxy.rs` 明确 Kill Switch 默认安全策略边界（默认阻断、无直连回退，见 `data-model.md`：`KillSwitchPolicy.enabled`、`KillSwitchPolicy.fallback_direct`）

**检查点**：可开始用户故事测试

---

## 阶段 3：用户故事 1 - 隧道不可用时阻断非授权直连（优先级：P1）🎯 MVP

**目标**：隧道失败时阻断，不直连

**独立测试**：隧道建立失败请求被明确拒绝；并发失败全部阻断；恢复后可转发

### 用户故事 1 的测试（先写失败测试）⚠️

- [x] T003 [US1] 在 `crates/gateway-entry/tests/kill_switch.rs` 编写隧道不可用时请求被阻断且不直连的回归测试（见 `data-model.md`：`TunnelAvailabilityState.state`、`BlockedRequest.direct_fallback_attempted`）
- [x] T004 [US1] 在 `crates/gateway-entry/tests/kill_switch.rs` 编写并发失败会话全部被阻断的回归测试（见 `data-model.md`：`KillSwitchPolicy.enabled`、`KillSwitchPolicy.fallback_direct`、`BlockedRequest.direct_fallback_attempted`）

### 用户故事 1 的实现

- [x] T005 [US1] 在 `crates/gateway-entry/src/proxy.rs` 做最小必要加固，确保隧道失败路径只返回阻断错误不尝试直连（见 `data-model.md`：`TunnelAvailabilityState.state`、`BlockedRequest.session_scope`）
- [x] T006 [US1] 运行 `cargo test -p gateway-entry --test kill_switch` 修复到绿灯

**检查点**：US1 可独立通过

---

## 阶段 4：用户故事 2 - Kill Switch 策略可配置且默认安全（优先级：P2）

**目标**：默认安全生效

**独立测试**：默认配置下隧道失败仍阻断

### 用户故事 2 的测试（先写失败测试）⚠️

- [x] T007 [US2] 在 `crates/gateway-entry/tests/kill_switch.rs` 编写默认配置下隧道失败仍阻断且错误可定位的回归测试（见 `data-model.md`：`TunnelAvailabilityState.reason`、`BlockedRequest.reason`）

### 用户故事 2 的实现

- [x] T008 [US2] 在 `crates/gateway-entry/src/model.rs`/`crates/gateway-entry/src/entry.rs` 确认默认配置路径保持安全阻断（无需新增关闭开关）
- [x] T009 [US2] 运行 `cargo test -p gateway-entry --test kill_switch` 修复到绿灯

**检查点**：US1 与 US2 可独立运行

---

## 阶段 5：用户故事 3 - 阻断事件可定位（优先级：P3）

**目标**：阻断错误可定位且不泄露敏感信息

**独立测试**：错误包含阻断原因类别，不包含凭据

### 用户故事 3 的测试（先写失败测试）⚠️

- [x] T010 [US3] 在 `crates/gateway-entry/tests/kill_switch.rs` 编写阻断错误不泄露敏感信息且隧道恢复后可正常转发的回归测试（见 `data-model.md`：`BlockedRequest.reason`、`TunnelAvailabilityState.state`）

### 用户故事 3 的实现

- [x] T011 [US3] 在 `crates/gateway-entry/src/proxy.rs` 校正错误信息，确保可定位且不泄露凭据（见 `data-model.md`：`BlockedRequest.reason`）
- [x] T012 [US3] 运行 `cargo test -p gateway-entry --test kill_switch` 修复到绿灯

**检查点**：所有用户故事可独立工作

---

## 阶段 6：完善与横切关注点

**目的**：全量回归

- [x] T013 [P] 对照 `specs/009-kill-switch/quickstart.md` 核对验收命令与范围说明
- [x] T014 运行 `cargo test -p gateway-entry` 与 `cargo test` 完成全工作区回归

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
- **US2（P2）**：确认默认安全
- **US3（P3）**：确认错误可定位/无泄露/恢复

### 并行机会

- T003/T004 同文件顺序编写
- T013 可在测试稳定后并行核对

## 并行示例：用户故事 1

```bash
# 顺序编写同文件回归测试：
Task: "在 crates/gateway-entry/tests/kill_switch.rs 编写隧道不可用时请求被阻断且不直连的回归测试"
Task: "在 crates/gateway-entry/tests/kill_switch.rs 编写并发失败会话全部被阻断的回归测试"
```

## 实施策略

### MVP 优先（仅用户故事 1）

1. 完成阶段 1-2
2. 完成 US1（T003-T006）
3. **暂停并验证**：`cargo test -p gateway-entry --test kill_switch`
4. 确认阻断无直连后再补默认安全与错误可定位

### 增量交付

1. 基线与策略边界确认
2. US1：隧道失败阻断（MVP）
3. US2：默认安全确认
4. US3：错误可定位与恢复
5. 全工作区回归

## 备注

- 所有任务遵循 `- [ ] T### [P?] [US?] ...` 格式
- 受约束字段已引用 `data-model.md` 的 `Entity.field`
- 本期不实现 OS 级全局 Kill Switch
