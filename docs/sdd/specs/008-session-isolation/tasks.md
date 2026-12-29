# 任务：会话隔离

**输入**：来自 `/specs/008-session-isolation/` 的设计文档  
**前置条件**：`plan.md`（必需）、`spec.md`（必需）、`research.md`、`data-model.md`、`contracts/`、`quickstart.md`

**测试**：必需（宪章要求 TDD/回归保障；FR-008 要求会话隔离回归测试）。先写失败/回归测试（红灯或先固化契约），再做必要最小加固（绿灯），最后回归。

**组织方式**：按用户故事分组，使每个故事都能独立实现和测试。

## 格式：`[ID] [P?] [Story] 描述`

- **[P]**：可并行执行（不同文件，且无未完成依赖）
- **[Story]**：任务所属用户故事（`[US1]`、`[US2]`、`[US3]`）
- 每个任务都包含准确文件路径

## 路径约定

- 入口库：`crates/gateway-entry/src/`
- 测试：`crates/gateway-entry/tests/`

## 阶段 1：初始化（共享基础设施）

**目的**：确认现有 per-connection 行为基线与测试落点

- [x] T001 确认 `crates/gateway-entry/src/entry.rs` 与 `crates/gateway-entry/src/proxy.rs` 的现有会话处理路径并运行 `cargo test -p gateway-entry` 建立基线

---

## 阶段 2：基础能力（阻塞前置条件）

**目的**：为会话隔离回归提供最小公共测试辅助

- [x] T002 在 `crates/gateway-entry/tests/common/mod.rs` 补充会话隔离测试所需的可控目标/请求辅助（不引入跨会话共享状态，见 `data-model.md`：`SessionContext.session_scope`）

**检查点**：可开始编写用户故事测试

---

## 阶段 3：用户故事 1 - 不同会话使用独立连接上下文（优先级：P1）🎯 MVP

**目标**：并发会话响应不串线、上下文不混用

**独立测试**：两个会话并发访问不同目标，各自只收到自己的响应

### 用户故事 1 的测试（先写失败测试）⚠️

- [x] T003 [US1] 在 `crates/gateway-entry/tests/session_isolation.rs` 编写并发双会话访问不同目标不串线的回归测试（见 `data-model.md`：`SessionContext.session_scope`、`SessionContext.client_stream`、`SessionContext.upstream_tunnel`、`SessionContext.request_buffer`、`SessionContext.route_result`）
- [x] T004 [US1] 在 `crates/gateway-entry/tests/session_isolation.rs` 编写连续会话不复用上一会话响应/上下文的回归测试（见 `data-model.md`：`SessionContext.session_scope`、`SessionContext.upstream_tunnel`）

### 用户故事 1 的实现

- [x] T005 [US1] 在 `crates/gateway-entry/src/entry.rs` 与 `crates/gateway-entry/src/proxy.rs` 做最小必要加固以保证每个会话独立上下文与独立错误路径（见 `data-model.md`：`SessionLifecycleState.state`、`SessionLifecycleState.error`）
- [x] T006 [US1] 运行 `cargo test -p gateway-entry --test session_isolation` 修复到绿灯

**检查点**：US1 可独立通过

---

## 阶段 4：用户故事 2 - 会话失败不污染其他会话（优先级：P2）

**目标**：一个会话失败不影响其他会话

**独立测试**：失败会话返回明确错误，正常会话同时成功

### 用户故事 2 的测试（先写失败测试）⚠️

- [x] T007 [US2] 在 `crates/gateway-entry/tests/session_isolation.rs` 编写一个会话上游失败而另一个会话成功的回归测试（见 `data-model.md`：`SessionLifecycleState.error`、`SessionContext.route_result`）

### 用户故事 2 的实现

- [x] T008 [US2] 在 `crates/gateway-entry/src/entry.rs` 校正会话失败处理，确保失败仅终止当前会话且不污染其他会话（见 `data-model.md`：`SessionLifecycleState.state`）
- [x] T009 [US2] 运行 `cargo test -p gateway-entry --test session_isolation` 修复到绿灯

**检查点**：US1 与 US2 可独立运行

---

## 阶段 5：用户故事 3 - 会话结束后上下文可回收（优先级：P3）

**目标**：会话结束后可新建独立会话；容量不足 Fail Closed

**独立测试**：关闭后新会话成功；超上限新会话被明确拒绝

### 用户故事 3 的测试（先写失败测试）⚠️

- [x] T010 [US3] 在 `crates/gateway-entry/tests/session_isolation.rs` 编写会话结束后新会话可独立建立的回归测试（见 `data-model.md`：`SessionLifecycleState.state`、`SessionContext.session_scope`）
- [x] T011 [US3] 在 `crates/gateway-entry/tests/session_isolation.rs` 编写并发上限不足时明确拒绝新会话的回归测试（见 `data-model.md`：`SessionAdmission.max_concurrent_sessions`、`SessionAdmission.admitted`）

### 用户故事 3 的实现

- [x] T012 [US3] 在 `crates/gateway-entry/src/entry.rs` 校正会话准入与回收路径，确保超限拒绝且不复用已有会话上下文（见 `data-model.md`：`SessionAdmission.admitted`、`SessionAdmission.max_concurrent_sessions`）
- [x] T013 [US3] 运行 `cargo test -p gateway-entry --test session_isolation` 修复到绿灯

**检查点**：所有用户故事可独立工作

---

## 阶段 6：完善与横切关注点

**目的**：全量回归

- [x] T014 [P] 对照 `specs/008-session-isolation/quickstart.md` 核对验收命令与范围说明
- [x] T015 运行 `cargo test -p gateway-entry` 与 `cargo test` 完成全工作区回归

---

## 依赖关系与执行顺序

### 阶段依赖

- **初始化（阶段 1）**：无依赖
- **基础能力（阶段 2）**：依赖阶段 1
- **US1（阶段 3）**：依赖阶段 2（MVP）
- **US2（阶段 4）**：依赖 US1 测试基线
- **US3（阶段 5）**：依赖阶段 2，可在 US1 后推进
- **完善（阶段 6）**：依赖所有故事完成

### 用户故事依赖

- **US1（P1）**：MVP，先交付
- **US2（P2）**：验证失败隔离
- **US3（P3）**：验证回收与准入 Fail Closed

### 并行机会

- T003/T004 同文件顺序编写
- T014 可在测试稳定后并行核对

## 并行示例：用户故事 1

```bash
# 顺序编写同文件回归测试：
Task: "在 crates/gateway-entry/tests/session_isolation.rs 编写并发双会话访问不同目标不串线的回归测试"
Task: "在 crates/gateway-entry/tests/session_isolation.rs 编写连续会话不复用上一会话响应/上下文的回归测试"
```

## 实施策略

### MVP 优先（仅用户故事 1）

1. 完成阶段 1-2
2. 完成 US1（T003-T006）
3. **暂停并验证**：`cargo test -p gateway-entry --test session_isolation`
4. 确认并发不串线后再做失败隔离与回收/准入

### 增量交付

1. 基线与测试辅助就绪
2. US1：并发会话独立（MVP）
3. US2：失败隔离
4. US3：回收与容量 Fail Closed
5. 全工作区回归

## 备注

- 所有任务遵循 `- [x] T### [P?] [US?] ...` 格式
- 受约束字段已引用 `data-model.md` 的 `Entity.field`
- 本期不覆盖 Cookie/Storage/OS 进程级会话隔离
