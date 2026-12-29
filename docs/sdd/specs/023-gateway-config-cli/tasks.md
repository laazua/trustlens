# 任务：网关配置文件与 CLI 启动入口

**输入**：来自 `/specs/023-gateway-config-cli/` 的设计文档  
**前置条件**：`plan.md`（必需）、`spec.md`（必需）、`research.md`、`data-model.md`、`contracts/`、`quickstart.md`

**测试**：必需（FR-005/SC-003 要求覆盖配置解析/校验与启动路径）。

**组织方式**：按用户故事分组，使每个故事都能独立实现和测试。

## 格式：`[ID] [P?] [Story] 描述`

- **[P]**：可以并行执行（涉及不同文件，且彼此无依赖）
- **[Story]**：任务所属的用户故事（例如 US1、US2）
- 在说明中包含准确的文件路径

## 阶段 1：初始化（共享基础设施）

**目的**：为配置加载与 CLI 入口准备依赖与模块骨架

- [x] T001 在 `crates/gateway-entry/Cargo.toml` 中添加 `serde`/`serde_derive`/`toml` 依赖并声明 `gateway-entry` bin 目标
- [x] T002 在 `crates/gateway-entry/src/config.rs` 创建配置模块骨架，并在 `crates/gateway-entry/src/lib.rs` 中导出模块

---

## 阶段 2：用户故事 1 - 通过配置文件启动网关（优先级：P1）🎯 MVP

**目标**：从 TOML 配置文件加载最小运行配置，校验后映射为可启动的网关配置。

**独立测试**：准备最小合法配置与非法配置，验证加载/校验结果；使用合法配置启动 gateway-entry 并完成一次本地代理请求。

### 用户故事 1 的测试

- [x] T003 [P] [US1] 在 `crates/gateway-entry/tests/config_cli.rs` 编写配置加载/校验回归测试（合法最小配置、缺失必填字段、非法字段、文件不存在/不可读）

### 用户故事 1 的实现

- [x] T004 [US1] 在 `crates/gateway-entry/src/config.rs` 实现 `GatewayConfig`/`EgressConfig`/`PolicyConfig` 的 TOML 解析与校验（见 `data-model.md`：`GatewayConfig.listen_addr`、`GatewayConfig.egresses`、`GatewayConfig.policy`、`EgressConfig.id`、`EgressConfig.kind`、`EgressConfig.endpoint`、`EgressConfig.enabled`、`PolicyConfig.default_egress_binding_id`）
- [x] T005 [US1] 在 `crates/gateway-entry/src/config.rs` 实现配置到 `RoutedGatewayEntryConfig` 与 egress connector 映射的构建函数（见 `data-model.md`：`GatewayConfig.listen_addr`、`GatewayConfig.egresses`、`GatewayConfig.policy`、`PolicyConfig.default_egress_binding_id`）
- [x] T006 [US1] 运行 `cargo test -p gateway-entry --test config_cli` 修复到绿灯

**检查点**：配置可被加载/校验并能构建可启动网关；非法配置 Fail Closed。

---

## 阶段 3：用户故事 2 - CLI 提供最小可用启动入口（优先级：P2）

**目标**：提供 `--help` 与 `run --config <path>` CLI 启动入口。

**独立测试**：执行 `--help` 查看用法；执行 `run --config <path>` 以合法配置启动并可处理请求。

### 用户故事 2 的测试

- [x] T007 [P] [US2] 在 `crates/gateway-entry/tests/config_cli.rs` 补充 CLI 参数解析/帮助输出/缺失参数错误的回归测试

### 用户故事 2 的实现

- [x] T008 [US2] 在 `crates/gateway-entry/src/bin/gateway_entry.rs` 实现最小参数解析（`--help`、`run --config <path>`）并调用 `crates/gateway-entry/src/config.rs` 加载配置后启动网关（见 `data-model.md`：`GatewayConfig.listen_addr`、`GatewayConfig.egresses`、`GatewayConfig.policy`）
- [x] T009 [US2] 运行 `cargo test -p gateway-entry --test config_cli` 修复到绿灯

**检查点**：CLI 可显示帮助并通过配置启动网关。

---

## 阶段 4：完善与横切关注点

**目的**：完成端到端验证与回归

- [x] T010 [P] 对照 `specs/023-gateway-config-cli/quickstart.md` 核对验收命令与示例配置
- [x] T011 运行 `cargo test` 完成全工作区回归

---

## 依赖关系与执行顺序

### 阶段依赖

- **初始化（阶段 1）**：无依赖，可立即开始
- **用户故事 1（阶段 2）**：依赖阶段 1 完成
- **用户故事 2（阶段 3）**：依赖阶段 2 的配置加载能力（复用 `config.rs`）
- **完善（阶段 4）**：依赖阶段 2、3 完成

### 用户故事依赖

- **用户故事 1（P1）**：阶段 1 完成后即可开始，不依赖其他故事
- **用户故事 2（P2）**：依赖 US1 的配置加载/构建能力；`--help` 可独立验证，但 `run --config` 需复用 US1

### 阶段内顺序

- 先写测试并确认失败，再实现
- 先模型/校验，再映射/启动接线
- 每个检查点后再进入下一阶段

### 并行机会

- T003 与 T007 涉及同一测试文件，不并行
- T010 可与其他收尾整理并行（不同文件）

---

## 并行示例：用户故事 1

```bash
# US1 测试与实现按 TDD 顺序推进（同一功能域，非并行）：
Task: "T003 [US1] 在 crates/gateway-entry/tests/config_cli.rs 编写配置加载/校验回归测试"
Task: "T004 [US1] 在 crates/gateway-entry/src/config.rs 实现解析与校验"
```

---

## 实施策略

### MVP 优先（仅用户故事 1）

1. 完成阶段 1：初始化
2. 完成阶段 2：用户故事 1
3. **暂停并验证**：用最小 TOML 配置启动网关并完成一次本地代理请求
4. 就绪后再推进 CLI 启动入口

### 增量交付

1. 初始化完成 → 模块/依赖就绪
2. 交付 US1 → 配置可加载并可启动（MVP）
3. 交付 US2 → CLI 可用
4. 运行全量回归并对照 quickstart 验证

## 备注

- 所有任务均遵循 `- [ ] Txxx [P?] [US?] 描述 + 路径` 格式
- 受约束字段已在实现任务中引用 `data-model.md` 的 `Entity.field`
- 非法/缺失配置必须 Fail Closed，不记录敏感凭据
