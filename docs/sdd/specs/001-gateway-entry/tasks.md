# 任务：正式网关入口

**输入**：来自 `/specs/001-gateway-entry/` 的设计文档  
**前置条件**：`plan.md`（必需）、`spec.md`（必需）、`research.md`、`data-model.md`、`contracts/`、`quickstart.md`

**测试**：必需（宪章要求 TDD；每个新增行为必须有回归测试）。每个故事先写失败测试（红灯），再实现（绿灯），最后重构。

**组织方式**：按用户故事分组，使每个故事都能独立实现和测试。

## 格式：`[ID] [P?] [Story] 描述`

- **[P]**：可并行执行（不同文件，且无未完成依赖）
- **[Story]**：任务所属用户故事（`[US1]`、`[US2]`、`[US3]`）
- 每个任务都包含准确文件路径

## 路径约定

- 工作区根：`Cargo.toml`
- 功能库：`crates/gateway-entry/Cargo.toml`、`crates/gateway-entry/src/`
- 测试：`crates/gateway-entry/tests/`

## 阶段 1：初始化（共享基础设施）

**目的**：创建 `gateway-entry` 独立库骨架并接入 workspace

- [X] T001 更新 `Cargo.toml` workspace members 并创建 `crates/gateway-entry/Cargo.toml`、`crates/gateway-entry/src/lib.rs` 骨架（按 plan.md）
- [X] T002 在 `crates/gateway-entry/Cargo.toml` 配置依赖（`tokio`、`hyper`、`hyper-util`、`http-body-util`、`bytes`、`thiserror`、`url`）并在 `crates/gateway-entry/src/lib.rs` 声明模块

---

## 阶段 2：基础能力（阻塞前置条件）

**目的**：建立共享模型、trait 边界、校验与测试辅助；完成前不得开始用户故事

**⚠️ 关键要求**：本阶段完成前，不能开始任何用户故事的实现

- [X] T003 在 `crates/gateway-entry/src/model.rs` 定义配置/状态/错误模型并导出（见 `data-model.md`：`GatewayEntryConfig.listen_addr`、`GatewayEntryConfig.egress`、`GatewayEntryConfig.max_connections`、`EgressBinding.id`、`EgressBinding.kind`、`EgressBinding.endpoint`、`GatewayEntryStatus.state`、`GatewayEntryStatus.listen_addr`、`GatewayEntryStatus.egress_id`、`GatewayEntryStatus.last_error`、`InboundConnection.target`、`ForwardingError` 各变体）
- [X] T004 [P] 在 `crates/gateway-entry/src/egress.rs` 定义 `EgressConnector` trait 与隧道接口（对齐 `contracts/gateway-entry-api.md`），引用 `data-model.md`：`InboundConnection.target`、`ForwardingError`
- [X] T005 [P] 在 `crates/gateway-entry/src/validate.rs` 实现配置校验与单元测试（非法地址/缺失字段/非法出口拒绝），引用 `data-model.md`：`GatewayEntryConfig.listen_addr`、`GatewayEntryConfig.egress`、`GatewayEntryConfig.max_connections`、`EgressBinding.id`、`EgressBinding.kind`、`EgressBinding.endpoint`
- [X] T006 [P] 在 `crates/gateway-entry/tests/common/mod.rs` 创建测试辅助（fake egress、可记录请求的本地目标服务、HTTP 代理客户端请求辅助）

**检查点**：基础能力就绪，可开始用户故事

---

## 阶段 3：用户故事 1 - 通过本地网关入口转发流量（优先级：P1）🎯 MVP

**目标**：客户端通过本地入口访问目标，流量经绑定出口转发并返回响应；请求语义不变

**独立测试**：运行 `cargo test -p gateway-entry --test entry_forwarding`（转发用例）；请求经 fake egress 到达目标并返回响应

### 用户故事 1 的测试（先写测试并确认失败）⚠️

- [X] T007 [US1] 在 `crates/gateway-entry/tests/entry_forwarding.rs` 编写失败回归测试：CONNECT 经出口转发成功、目标 path/query 原样保留、并发 10 请求互不混淆（覆盖 C-003/C-004/C-008，见 `data-model.md`：`InboundConnection.target`）

### 用户故事 1 的实现

- [X] T008 [US1] 在 `crates/gateway-entry/src/proxy.rs` 实现 HTTP 代理入口请求处理（支持 CONNECT 与普通 HTTP 代理请求），通过 `EgressConnector` 建立隧道并双向转发（见 `data-model.md`：`InboundConnection.target`、`ForwardingError`）
- [X] T009 [US1] 在 `crates/gateway-entry/src/entry.rs` 实现 `GatewayEntry` 启动/监听最小路径（绑定监听地址、接受连接、为每连接派发独立任务），引用 `data-model.md`：`GatewayEntryConfig.listen_addr`、`GatewayEntryConfig.egress`、`GatewayEntryStatus.state`
- [X] T010 [US1] 在 `crates/gateway-entry/src/lib.rs` 导出公共 API，运行 `cargo test -p gateway-entry --test entry_forwarding` 确认转发用例由红转绿

**检查点**：US1 可独立通过转发回归测试（MVP）

---

## 阶段 4：用户故事 2 - 入口可配置且状态可见（优先级：P2）

**目标**：入口可配置启动/停止，状态可查询；非法配置不半启动

**独立测试**：运行 `cargo test -p gateway-entry --test entry_lifecycle`

### 用户故事 2 的测试（先写测试并确认失败）⚠️

- [X] T011 [US2] 在 `crates/gateway-entry/tests/entry_lifecycle.rs` 编写失败回归测试：合法配置启动后状态 Running 且含监听地址/出口标识；非法配置拒绝启动；停止后状态 Stopped 且不接受新连接（覆盖 C-001/C-002/C-007，见 `data-model.md`：`GatewayEntryStatus.state`、`GatewayEntryStatus.listen_addr`、`GatewayEntryStatus.egress_id`、`GatewayEntryStatus.last_error`）

### 用户故事 2 的实现

- [X] T012 [US2] 在 `crates/gateway-entry/src/entry.rs` 完善生命周期与状态管理（Starting/Running/Stopped/Failed 迁移、停止接收新连接、失败不半启动），引用 `data-model.md`：`GatewayEntryStatus.state`、`GatewayEntryStatus.last_error`
- [X] T013 [US2] 在 `crates/gateway-entry/src/validate.rs` 与 `crates/gateway-entry/src/entry.rs` 补齐启动前校验与错误归因（`EntryError`），运行 `cargo test -p gateway-entry --test entry_lifecycle` 确认由红转绿

**检查点**：US2 可独立验证，入口状态与生命周期可观测

---

## 阶段 5：用户故事 3 - 出口不可用时安全失败（优先级：P3）

**目标**：出口不可用时 Fail Closed，不回退直连；错误归因清晰且最小化

**独立测试**：运行 `cargo test -p gateway-entry --test entry_forwarding -- fail_closed`（或同文件 Fail Closed 用例）

### 用户故事 3 的测试（先写测试并确认失败）⚠️

- [X] T014 [US3] 在 `crates/gateway-entry/tests/entry_forwarding.rs` 增加失败回归测试：出口不可用返回出口侧错误且目标未被直连；错误/状态不含请求正文与凭据（覆盖 C-005/C-006/C-009，见 `data-model.md`：`ForwardingError`、`EgressBinding.endpoint`）

### 用户故事 3 的实现

- [X] T015 [US3] 在 `crates/gateway-entry/src/proxy.rs` 与 `crates/gateway-entry/src/model.rs` 固化 Fail Closed 与错误归因（EgressError/TargetError/EntryError），确保无直连回退并收敛敏感字段（见 `data-model.md`：`ForwardingError`、`GatewayEntryStatus.last_error`）

**检查点**：US1/US2/US3 均可独立工作，Fail Closed 成立

---

## 阶段 6：完善与横切关注点

**目的**：全量回归与快速验证

- [X] T016 [P] 在 `crates/gateway-entry/tests/entry_forwarding.rs` 补充一个并发下出口失败不泄露上下文的回归断言（如尚未覆盖），引用 `data-model.md`：`InboundConnection.target`、`ForwardingError`
- [X] T017 在仓库根目录执行 `cargo test -p gateway-entry`，按 `specs/001-gateway-entry/quickstart.md` 完成验证并修正问题

---

## 依赖关系与执行顺序

### 阶段依赖

- **初始化（阶段 1）**：无依赖，可立即开始
- **基础能力（阶段 2）**：依赖阶段 1，阻塞所有用户故事
- **用户故事（阶段 3+）**：依赖阶段 2；按 P1 → P2 → P3 顺序推进
- **完善（阶段 6）**：依赖计划交付的用户故事完成

### 用户故事依赖

- **US1（P1）**：阶段 2 后即可开始（MVP）
- **US2（P2）**：阶段 2 后可开始；复用 entry 生命周期骨架，通过 `entry_lifecycle.rs` 独立验证
- **US3（P3）**：阶段 2 后可开始；在转发路径上加固 Fail Closed，通过 `entry_forwarding.rs` 独立验证

### 每个用户故事内部

- 先写测试并确认失败（红灯），再实现（绿灯），最后重构
- 模型/校验先于运行时逻辑
- 运行时逻辑先于导出与整体验证

### 并行机会

- T004/T005/T006 可在 T003 后并行（不同文件）
- T016 可与文档/收尾整理并行（不同文件上下文）

## 并行示例：基础能力

```bash
Task: "T004 在 crates/gateway-entry/src/egress.rs 定义 EgressConnector trait"
Task: "T005 在 crates/gateway-entry/src/validate.rs 实现配置校验"
Task: "T006 在 crates/gateway-entry/tests/common/mod.rs 创建测试辅助"
```

## 实施策略

### MVP 优先（仅 US1）

1. 完成阶段 1：初始化
2. 完成阶段 2：基础能力
3. 完成阶段 3：US1
4. **暂停并验证**：运行 `entry_forwarding` 转发用例
5. 演示/验收

### 增量交付

1. 初始化 + 基础能力 → 基础就绪
2. US1 → 独立测试 → MVP
3. US2 → 独立测试 → 可运维入口
4. US3 → 独立测试 → Fail Closed 加固
5. 每个故事独立增值，不破坏前序行为

## 备注

- 所有任务都遵循清单格式（复选框、ID、可选 [P]、故事标签、文件路径）
- 受约束字段已显式引用 `data-model.md` 的 `Entity.field`
- 不引入 SOCKS5、多出口选择/轮换、远程管理与认证

## Phase 7: Convergence

- [X] T018 [US2] 在 `crates/gateway-entry/tests/entry_lifecycle.rs` 补充监听地址已占用时启动失败的回归测试，断言返回 `EntryError` 且状态不进入 `Running`（无半启动） per FR-006 (missing)
- [X] T019 [US3] 在 `crates/gateway-entry/tests/entry_forwarding.rs` 补充目标侧不可达但出口可用时返回 `TargetError` 归因的回归测试，验证与 `EgressError` 可区分 per FR-009, SC-004 (missing)
- [X] T020 [US1] 在 `crates/gateway-entry/tests/entry_forwarding.rs` 补充并发请求下出口失败不泄露上下文的回归断言（多连接同时触发 Fail Closed，结果互不混淆） per FR-010, SC-005, T016 (partial)
- [X] T021 [US2] 在 `crates/gateway-entry/src/entry.rs` 落实 `GatewayEntryConfig.max_connections` 的连接上限控制（超限拒绝新连接，不影响已建立连接），并在 `crates/gateway-entry/tests/entry_lifecycle.rs` 补回归测试 per data-model.md:GatewayEntryConfig.max_connections, plan:技术背景 (partial)
