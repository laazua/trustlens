# 任务：网关入口按 Domain 路由出口

**输入**：来自 `/specs/005-gateway-domain-routing/` 的设计文档  
**前置条件**：`plan.md`（必需）、`spec.md`（必需）、`research.md`、`data-model.md`、`contracts/`、`quickstart.md`

**测试**：必需（宪章要求 TDD；每个新增/变更行为必须有回归测试）。先写失败测试（红灯），再实现（绿灯），最后回归。

**组织方式**：按用户故事分组，使每个故事都能独立实现和测试。

## 格式：`[ID] [P?] [Story] 描述`

- **[P]**：可并行执行（不同文件，且无未完成依赖）
- **[Story]**：任务所属用户故事（`[US1]`、`[US2]`、`[US3]`）
- 每个任务都包含准确文件路径

## 路径约定

- 工作区根：`Cargo.toml`
- 入口库：`crates/gateway-entry/Cargo.toml`、`crates/gateway-entry/src/`
- 测试：`crates/gateway-entry/tests/`

## 阶段 1：初始化（共享基础设施）

**目的**：为 gateway-entry 增加 domain 策略依赖并准备路由配置骨架

- [X] T001 在 `crates/gateway-entry/Cargo.toml` 新增 `domain-egress-policy` workspace 依赖（path 依赖），保留现有依赖
- [X] T002 在 `crates/gateway-entry/src/lib.rs` 导出路由相关公共类型占位（`RoutedGatewayEntryConfig`）并保持编译通过

---

## 阶段 2：基础能力（阻塞前置条件）

**目的**：建立路由配置/校验/注册表基础；完成前不得开始用户故事

**⚠️ 关键要求**：本阶段完成前，不能开始用户故事行为改造

- [X] T003 在 `crates/gateway-entry/src/model.rs` 定义 `RoutedGatewayEntryConfig`（见 `data-model.md`：`RoutedGatewayEntryConfig.listen_addr`、`RoutedGatewayEntryConfig.policy`、`RoutedGatewayEntryConfig.egresses`、`RoutedGatewayEntryConfig.max_connections`）并调整 `GatewayEntry` 构造所需类型
- [X] T004 在 `crates/gateway-entry/src/validate.rs` 实现路由配置校验：监听地址/连接数/egress 合法性与唯一性/策略合法性/策略引用 id 存在/connector 覆盖性（见 `data-model.md`：`RoutedGatewayEntryConfig.listen_addr`、`RoutedGatewayEntryConfig.max_connections`、`RoutedGatewayEntryConfig.egresses`、`RoutedGatewayEntryConfig.policy`、`EgressBindingRegistry.connectors`）
- [X] T005 在 `crates/gateway-entry/src/entry.rs` 将 `GatewayEntry` 改为接收 `RoutedGatewayEntryConfig` 与 `HashMap<String, C>` connector 注册表（见 `data-model.md`：`EgressBindingRegistry.connectors`），保持 start/stop/status 语义
- [X] T006 在 `crates/gateway-entry/tests/entry_lifecycle.rs`、`crates/gateway-entry/tests/entry_forwarding.rs`、`crates/gateway-entry/src/validate.rs` 测试中将现有单出口配置迁移为路由配置（单规则+默认或精确规则+对应 connector map），保持既有断言语义
- [X] T007 运行 `cargo test -p gateway-entry` 确认迁移后现有基线通过

**检查点**：路由配置骨架与现有回归基线就绪

---

## 阶段 3：用户故事 1 - 按目标 Domain 选择出口并转发（优先级：P1）🎯 MVP

**目标**：按请求 Domain 解析策略并通过命中出口 connector 转发

**独立测试**：两个 Domain 命中不同出口绑定，分别通过对应 connector 转发，互不串用

### 用户故事 1 的测试（先写失败测试）⚠️

- [X] T008 [US1] 在 `crates/gateway-entry/tests/domain_routing.rs` 编写 HTTP 代理请求按 Domain 路由到不同出口的失败测试（见 `data-model.md`：`DomainRouteDecision.domain`、`DomainRouteDecision.egress_id`、`DomainRouteDecision.source`）
- [X] T009 [US1] 在 `crates/gateway-entry/tests/domain_routing.rs` 编写 CONNECT 请求按 Domain 路由到不同出口的失败测试（见 `data-model.md`：`RoutedGatewayEntryConfig.policy`、`RoutedGatewayEntryConfig.egresses`）

### 用户故事 1 的实现

- [X] T010 [US1] 在 `crates/gateway-entry/src/proxy.rs` 实现目标 Domain 提取（CONNECT authority host、HTTP 绝对 URI host）并调用 `DomainPolicyResolver::resolve` 选择出口 id（见 `data-model.md`：`DomainRouteDecision.domain`、`DomainRouteDecision.egress_id`）
- [X] T011 [US1] 在 `crates/gateway-entry/src/proxy.rs` 与 `crates/gateway-entry/src/entry.rs` 按选中 egress id 从 connector 注册表获取 connector 并转发（见 `data-model.md`：`EgressBindingRegistry.connectors`、`DomainRouteDecision.egress_id`）
- [X] T012 [US1] 运行 `cargo test -p gateway-entry --test domain_routing` 修复到绿灯

**检查点**：用户故事 1 可独立运行并通过测试

---

## 阶段 4：用户故事 2 - 未命中或绑定不可用时 Fail Closed（优先级：P2）

**目标**：未命中/非法 Domain/绑定缺失/连接失败时拒绝请求，不直连不回退

**独立测试**：未命中、缺失 connector、connector 失败、非法 Domain 均被拒绝

### 用户故事 2 的测试（先写失败测试）⚠️

- [X] T013 [US2] 在 `crates/gateway-entry/tests/domain_routing.rs` 编写未命中 Domain 与非法 Domain 被 Fail Closed 拒绝的回归测试（见 `data-model.md`：`RoutedGatewayEntryConfig.policy`、`DomainRouteDecision.domain`）
- [X] T014 [US2] 在 `crates/gateway-entry/tests/domain_routing.rs` 编写命中但 connector 缺失/连接失败时 Fail Closed 的回归测试（见 `data-model.md`：`EgressBindingRegistry.connectors`、`RoutedGatewayEntryConfig.egresses`）

### 用户故事 2 的实现

- [X] T015 [US2] 在 `crates/gateway-entry/src/proxy.rs` 对策略拒绝（NoMatch/InvalidDomain/InvalidPolicy）返回明确 HTTP 错误响应并不建立上游连接（见 `data-model.md`：`DomainRouteDecision.domain`）
- [X] T016 [US2] 在 `crates/gateway-entry/src/proxy.rs` 对注册表缺失 connector 与 connector 连接失败执行 Fail Closed 处理（见 `data-model.md`：`EgressBindingRegistry.connectors`、`DomainRouteDecision.egress_id`）
- [X] T017 [US2] 在 `crates/gateway-entry/src/validate.rs` 补齐策略引用 id/默认出口 id 与 egress 集合一致性的校验错误字段映射（见 `data-model.md`：`RoutedGatewayEntryConfig.policy`、`RoutedGatewayEntryConfig.egresses`）
- [X] T018 [US2] 运行 `cargo test -p gateway-entry --test domain_routing` 修复到绿灯

**检查点**：用户故事 1 与 2 都可独立运行

---

## 阶段 5：用户故事 3 - 同时支持现有代理请求形态（优先级：P3）

**目标**：CONNECT/HTTP 两种形态均支持路由与 Fail Closed，既有生命周期/并发不回归

**独立测试**：两种请求形态的路由/拒绝用例通过；现有 lifecycle/forwarding 测试通过

### 用户故事 3 的测试（回归验证）⚠️

- [X] T019 [US3] 在 `crates/gateway-entry/tests/entry_forwarding.rs` 增补/确认 CONNECT 与普通 HTTP 在路由配置下的回归用例（见 `data-model.md`：`RoutedGatewayEntryConfig.policy`、`RoutedGatewayEntryConfig.egresses`）
- [X] T020 [US3] 运行 `cargo test -p gateway-entry --test entry_lifecycle` 与 `cargo test -p gateway-entry --test entry_forwarding` 验证既有行为不回归

### 用户故事 3 的实现

- [X] T021 [US3] 如回归暴露问题，在 `crates/gateway-entry/src/proxy.rs` 或 `crates/gateway-entry/src/entry.rs` 做最小兼容修复（保持 Fail Closed 与现有生命周期语义）

**检查点**：所有用户故事可独立工作

---

## 阶段 6：完善与横切关注点

**目的**：全量回归与收尾

- [X] T022 [P] 对照 `specs/005-gateway-domain-routing/quickstart.md` 核对验收命令与示例
- [X] T023 运行 `cargo test -p gateway-entry` 与 `cargo test` 完成全工作区回归

---

## 依赖关系与执行顺序

### 阶段依赖

- **初始化（阶段 1）**：无依赖，可立即开始
- **基础能力（阶段 2）**：依赖阶段 1，阻塞所有用户故事
- **用户故事（阶段 3+）**：依赖阶段 2；US2/US3 依赖 US1 的路由骨架
- **完善（阶段 6）**：依赖所有计划交付故事完成

### 用户故事依赖

- **用户故事 1（P1）**：基础能力后可开始，MVP
- **用户故事 2（P2）**：依赖 US1，补 Fail Closed 分支
- **用户故事 3（P3）**：依赖 US1/US2，做兼容回归

### 每个用户故事内部

- 先写测试并确认失败（红灯）
- 再做最小实现到绿灯
- 最后回归验证

### 并行机会

- T003/T004 可并行（不同文件）
- T008/T009 同文件建议顺序编写
- T013/T014 同文件建议顺序编写

## 并行示例：用户故事 1

```bash
# 顺序编写用户故事 1 的失败测试（同文件）：
Task: "在 crates/gateway-entry/tests/domain_routing.rs 编写 HTTP 代理请求按 Domain 路由到不同出口的失败测试"
Task: "在 crates/gateway-entry/tests/domain_routing.rs 编写 CONNECT 请求按 Domain 路由到不同出口的失败测试"
```

## 实施策略

### MVP 优先（仅用户故事 1）

1. 完成阶段 1：初始化
2. 完成阶段 2：基础能力（含现有测试迁移）
3. 完成阶段 3：用户故事 1
4. **暂停并验证**：运行 `cargo test -p gateway-entry --test domain_routing`
5. 确认 Domain 路由可用后再扩展 Fail Closed

### 增量交付

1. 初始化 + 基础能力 → 配置/注册表就绪
2. 加入 US1 → 路由转发 MVP
3. 加入 US2 → Fail Closed 安全闭环
4. 加入 US3 → 形态兼容与回归确认
5. 最后全工作区回归

## 备注

- 所有任务遵循 `- [ ] T### [P?] [US?] ...` 格式
- 任何实现任务涉及受约束字段时已引用 `data-model.md` 的 `Entity.field`
- 不引入热更新、健康检查、动态发现、直连回退

## Phase 7: Convergence

- [X] T024 [P] 在 `crates/gateway-entry/tests/domain_routing.rs` 补充 HTTP 代理请求非法 Domain（触发策略 `InvalidDomain`）的 Fail Closed 回归测试 per FR-006, US2/AC4 (partial)
