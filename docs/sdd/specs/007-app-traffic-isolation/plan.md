# 实施计划：应用流量隔离

**分支**：`007-app-traffic-isolation` | **日期**：2026-12-29 | **规格**：`/specs/007-app-traffic-isolation/spec.md`  
**输入**：来自 `/specs/007-app-traffic-isolation/spec.md` 的功能规格

## 摘要

补齐 PRD 原义 TI-002“应用流量隔离”：新增独立库 `crates/app-isolation`，定义应用隔离通道（Application Isolation Channel）配置模型与校验，并提供按通道独立启动 `gateway-entry` 的运行时管理器。每个通道拥有独立监听地址、独立路由/出口配置与独立 connector 映射；请求归属由接入监听通道确定；配置错误、通道缺失或出口不可用时 Fail Closed（失败即关闭），不跨通道回退。

## 技术背景

**语言 / 版本**：Rust（stable，edition 2024）  
**主要依赖**：`gateway-entry`（复用入口与路由能力）、`domain-egress-policy`、`egress-binding`、`tokio`、`thiserror`  
**存储**：N/A（内存配置）  
**测试**：`cargo test -p app-isolation`、`cargo test`  
**目标平台**：Linux  
**项目类型**：Rust workspace library crate（新增 `crates/app-isolation`）  
**性能目标**：通道选择为 O(1)（按监听通道接入）；校验按通道数线性  
**约束**：不共享通道间 connector/连接上下文；不引入直连回退；不泄露敏感凭据；不做 OS 级进程劫持/透明代理  
**规模 / 范围**：新增 1 个 crate + 最小测试；不修改 `gateway-entry` 既有行为

## 宪章检查

*门禁：阶段 0 研究前通过；阶段 1 设计后复核通过。*

| 原则 | 检查 | 结论 |
|------|------|------|
| I. 独立库优先 | 新增 `crates/app-isolation`，独立模型/校验/测试；复用 `gateway-entry` 作为组合依赖 | 通过 |
| II. 面向接口开发 | 运行时依赖 `EgressConnector` trait；通道管理器通过 trait 边界接收 connector 工厂/实例映射 | 通过 |
| III. 测试驱动开发（不可协商） | 先写配置校验/隔离/Fail Closed 失败测试再实现 | 通过（实施阶段执行） |
| IV. 回归测试保障 | 新增 app-isolation 回归测试；全工作区 `cargo test` 保持通过 | 通过（实施阶段执行） |
| 技术与安全约束 | 不记录凭据；Fail Closed；边界校验 | 通过 |

**门禁结果（设计前）**：通过，无违反项。

## 项目结构

### 文档（本功能）

```text
specs/007-app-traffic-isolation/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── app-channel-contract.md
└── tasks.md
```

### 源代码（仓库根目录）

```text
Cargo.toml                               # workspace 新增 app-isolation

crates/app-isolation/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   ├── model.rs                         # ApplicationIsolationChannelConfig / AppIsolationConfig
│   ├── error.rs                         # ChannelConfigError / ChannelRuntimeError
│   ├── validate.rs                      # 唯一性/必填/边界校验
│   └── manager.rs                       # 按通道独立启动 GatewayEntry
└── tests/
    ├── channel_validation.rs
    └── channel_isolation.rs
```

**结构决策**：新增独立 crate `app-isolation`；不修改 `gateway-entry` 对外契约，仅组合使用。

## 复杂度追踪

无宪章违反项。
