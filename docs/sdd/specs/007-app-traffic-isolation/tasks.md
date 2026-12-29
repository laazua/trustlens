# 任务：应用流量隔离

**输入**：来自 `/specs/007-app-traffic-isolation/` 的设计文档  
**前置条件**：`plan.md`（必需）、`spec.md`（必需）、`research.md`、`data-model.md`、`contracts/`、`quickstart.md`

**测试**：必需（宪章要求 TDD；FR-009 要求隔离/Fail Closed/并发回归测试）。先写失败测试（红灯），再实现（绿灯），最后回归。

**组织方式**：按用户故事分组，使每个故事都能独立实现和测试。

## 格式：`[ID] [P?] [Story] 描述`

- **[P]**：可并行执行（不同文件，且无未完成依赖）
- **[Story]**：任务所属用户故事（`[US1]`、`[US2]`、`[US3]`）
- 每个任务都包含准确文件路径

## 路径约定

- 新增库：`crates/app-isolation/src/`
- 测试：`crates/app-isolation/tests/`
- Workspace：`Cargo.toml`

## 阶段 1：初始化（共享基础设施）

**目的**：创建独立 crate 骨架并接入 workspace

- [x] T001 在 `crates/app-isolation/Cargo.toml` 与 `crates/app-isolation/src/lib.rs` 创建 `app-isolation` 库骨架，并在 `Cargo.toml` 注册 workspace 成员
- [x] T002 [P] 在 `crates/app-isolation/src/error.rs` 定义通道配置/运行时错误类型骨架（错误需可携带通道标识）

---

## 阶段 2：基础能力（阻塞前置条件）

**目的**：建立通道配置模型与校验，阻塞所有用户故事

**⚠️ 关键要求**：本阶段完成前，不能开始任何用户故事实现

- [x] T003 在 `crates/app-isolation/src/model.rs` 定义 `ApplicationIsolationChannelConfig`（见 `data-model.md`：`ApplicationIsolationChannelConfig.channel_id`、`ApplicationIsolationChannelConfig.listen_addr`、`ApplicationIsolationChannelConfig.policy`、`ApplicationIsolationChannelConfig.egresses`、`ApplicationIsolationChannelConfig.max_connections`、`ApplicationIsolationChannelConfig.enabled`）与 `AppIsolationConfig`（见 `data-model.md`：`AppIsolationConfig.channels`）
- [x] T004 在 `crates/app-isolation/src/validate.rs` 实现通道配置校验（见 `data-model.md`：`ApplicationIsolationChannelConfig.channel_id`、`ApplicationIsolationChannelConfig.listen_addr`、`ApplicationIsolationChannelConfig.egresses`、`AppIsolationConfig.channels`）并在 `crates/app-isolation/src/lib.rs` 导出
- [x] T005 在 `crates/app-isolation/tests/channel_validation.rs` 编写配置校验基础测试（空/重复 `ApplicationIsolationChannelConfig.channel_id`、空/重复 `ApplicationIsolationChannelConfig.listen_addr`、空 `AppIsolationConfig.channels` 被拒绝）

**检查点**：配置模型与校验可用，可开始用户故事

---

## 阶段 3：用户故事 1 - 为不同应用分配独立网络通道（优先级：P1）🎯 MVP

**目标**：两个应用通道各自通过独立监听地址与独立出口转发，互不串路

**独立测试**：配置两个通道绑定不同出口，从两个监听地址发请求，分别命中各自出口

### 用户故事 1 的测试（先写失败测试）⚠️

- [x] T006 [US1] 在 `crates/app-isolation/tests/channel_isolation.rs` 编写双通道隔离失败测试（两个通道分别命中各自出口，见 `data-model.md`：`RequestChannelContext.channel_id`、`RequestChannelContext.listen_addr`、`RequestChannelContext.egress_binding_id`）
- [x] T007 [US1] 在 `crates/app-isolation/tests/channel_isolation.rs` 编写并发跨通道请求不串路失败测试（见 `data-model.md`：`RequestChannelContext.channel_id`、`RequestChannelContext.egress_binding_id`）

### 用户故事 1 的实现

- [x] T008 [US1] 在 `crates/app-isolation/src/manager.rs` 实现按通道独立启动 `GatewayEntry` 的 `AppIsolationManager`（每通道独立 connector 映射，见 `data-model.md`：`ApplicationIsolationChannelConfig.listen_addr`、`ApplicationIsolationChannelConfig.policy`、`ApplicationIsolationChannelConfig.egresses`、`ApplicationIsolationChannelConfig.max_connections`）
- [x] T009 [US1] 在 `crates/app-isolation/src/manager.rs` 暴露通道运行状态查询（见 `data-model.md`：`ChannelRuntimeState.channel_id`、`ChannelRuntimeState.state`、`ChannelRuntimeState.listen_addr`、`ChannelRuntimeState.last_error`）并在 `crates/app-isolation/src/lib.rs` 导出
- [x] T010 [US1] 运行 `cargo test -p app-isolation --test channel_isolation` 修复到绿灯

**检查点**：US1 可独立通过（MVP）

---

## 阶段 4：用户故事 2 - 阻止跨应用通道泄漏（优先级：P2）

**目标**：通道不可用/出口失败时 Fail Closed，不跨通道回退

**独立测试**：通道 A 出口失败时 A 返回明确错误，B 仍正常；未配置通道不被接受

### 用户故事 2 的测试（先写失败测试）⚠️

- [x] T011 [US2] 在 `crates/app-isolation/tests/channel_isolation.rs` 编写通道出口失败时 Fail Closed 且不影响其他通道的失败测试（见 `data-model.md`：`ChannelRuntimeState.last_error`、`RequestChannelContext.channel_id`）
- [x] T012 [US2] 在 `crates/app-isolation/tests/channel_isolation.rs` 编写禁用/缺失 connector 通道拒绝启动的失败测试（见 `data-model.md`：`ApplicationIsolationChannelConfig.enabled`、`ApplicationIsolationChannelConfig.channel_id`）

### 用户故事 2 的实现

- [x] T013 [US2] 在 `crates/app-isolation/src/manager.rs` 实现启动/转发失败的通道级 Fail Closed 错误处理（错误含 `channel_id`，不泄露凭据，见 `data-model.md`：`ChannelRuntimeState.state`、`ChannelRuntimeState.last_error`）
- [x] T014 [US2] 运行 `cargo test -p app-isolation --test channel_isolation` 修复到绿灯

**检查点**：US1 与 US2 可独立运行

---

## 阶段 5：用户故事 3 - 应用通道配置可独立管理（优先级：P3）

**目标**：配置可独立校验，错误可定位

**独立测试**：重复标识/缺失绑定/空字段配置被拒绝并给出可定位错误

### 用户故事 3 的测试（先写失败测试）⚠️

- [x] T015 [US3] 在 `crates/app-isolation/tests/channel_validation.rs` 编写缺失出口绑定与非法策略引用的失败测试（见 `data-model.md`：`ApplicationIsolationChannelConfig.egresses`、`ApplicationIsolationChannelConfig.policy`）
- [x] T016 [US3] 在 `crates/app-isolation/tests/channel_validation.rs` 编写禁用通道与重复 listen_addr 冲突的失败测试（见 `data-model.md`：`ApplicationIsolationChannelConfig.enabled`、`ApplicationIsolationChannelConfig.listen_addr`）

### 用户故事 3 的实现

- [x] T017 [US3] 在 `crates/app-isolation/src/validate.rs` 完善配置校验与可定位错误（含 `channel_id`/字段路径，见 `data-model.md`：`ApplicationIsolationChannelConfig.channel_id`、`ApplicationIsolationChannelConfig.listen_addr`、`ApplicationIsolationChannelConfig.egresses`、`ApplicationIsolationChannelConfig.policy`）
- [x] T018 [US3] 运行 `cargo test -p app-isolation --test channel_validation` 修复到绿灯

**检查点**：所有用户故事可独立工作

---

## 阶段 6：完善与横切关注点

**目的**：全量回归与验收对齐

- [x] T019 [P] 对照 `specs/007-app-traffic-isolation/quickstart.md` 核对验收命令与范围说明
- [x] T020 运行 `cargo test -p app-isolation` 与 `cargo test` 完成全工作区回归

---

## 依赖关系与执行顺序

### 阶段依赖

- **初始化（阶段 1）**：无依赖
- **基础能力（阶段 2）**：依赖阶段 1，阻塞所有用户故事
- **US1（阶段 3）**：依赖阶段 2（MVP）
- **US2（阶段 4）**：依赖 US1 运行时能力
- **US3（阶段 5）**：依赖阶段 2，可与 US1/US2 部分并行但建议在 US2 后收口
- **完善（阶段 6）**：依赖所有故事完成

### 用户故事依赖

- **US1（P1）**：MVP，先交付
- **US2（P2）**：在 US1 基础上验证 Fail Closed
- **US3（P3）**：补齐配置管理/校验完整性

### 并行机会

- T001 与 T002 可并行（不同文件）
- T015/T016 在同一测试文件内顺序编写
- T019 可在实现稳定后并行核对

## 并行示例：用户故事 1

```bash
# 先顺序编写同文件失败测试：
Task: "在 crates/app-isolation/tests/channel_isolation.rs 编写双通道隔离失败测试"
Task: "在 crates/app-isolation/tests/channel_isolation.rs 编写并发跨通道请求不串路失败测试"
```

## 实施策略

### MVP 优先（仅用户故事 1）

1. 完成阶段 1-2
2. 完成 US1（T006-T010）
3. **暂停并验证**：`cargo test -p app-isolation --test channel_isolation`
4. 确认双通道隔离后再做 Fail Closed 与配置完善

### 增量交付

1. crate 骨架 + 配置模型/校验
2. US1：双通道独立转发（MVP）
3. US2：失败/禁用 Fail Closed
4. US3：配置校验与可定位错误完善
5. 全工作区回归

## 备注

- 所有任务遵循 `- [x] T### [P?] [US?] ...` 格式
- 受约束字段已引用 `data-model.md` 的 `Entity.field`
- 不做 OS 级进程劫持/透明代理/Network Namespace

## Phase 7: Convergence

- [x] T021 在 `crates/app-isolation/src/manager.rs` 修复部分启动失败时的资源泄漏：任一通道校验/启动失败前先停止已启动通道，并在 `crates/app-isolation/tests/channel_isolation.rs` 增加回归测试（见 `data-model.md`：`ChannelRuntimeState.state`、`ChannelRuntimeState.last_error`） per FR-007, US2/AC1 (partial)
