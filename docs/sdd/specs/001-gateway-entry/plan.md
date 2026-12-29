# 实施计划：正式网关入口

**分支**：`001-gateway-entry` | **日期**：2026-12-28 | **规格**：[spec.md](./spec.md)  
**输入**：来自 `/specs/001-gateway-entry/spec.md` 的功能规格

## 摘要

交付 `gateway-entry` 独立 Rust 库，提供本地 HTTP 代理入口（Gateway Entry）的最小可用能力：按配置监听、绑定单一出口、将请求通过出口转发、暴露运行状态、支持停止、出口不可用时 Fail Closed。设计以 trait 抽象入口与出口边界（`GatewayEntry`/`EgressConnector`），入口运行时使用 `tokio` + `hyper` 实现 CONNECT/HTTP 转发；测试通过 fake egress 与本地目标服务验证转发、状态、错误归因与并发隔离。

## 技术背景

**语言 / 版本**：Rust stable（1.75+，workspace 默认工具链）  
**主要依赖**：`tokio`（rt-multi-thread, net, sync, macros, time）、`hyper`（http1, server, client）、`hyper-util`、`http-body-util`、`bytes`、`thiserror`、`url`  
**存储**：N/A（仅内存态运行状态）  
**测试**：`cargo test`（单元测试 + 集成回归测试）；本地 mock 出口/目标服务  
**目标平台**：Linux（本地 MVP）；代码保持跨平台 Rust  
**项目类型**：library（Cargo workspace 成员 crate）  
**性能目标**：本地 MVP 支持 >=10 并发连接且响应正确；功能正确优先于吞吐优化  
**约束**：Fail Closed（出口不可用不得直连）；不记录请求正文/凭据；单入口单出口；仅 HTTP 代理入口；监听/配置非法时不得半启动  
**规模 / 范围**：单入口、单出口绑定、小规模并发、本机访问

## 宪章检查

*门禁：阶段 0 研究开始前通过；阶段 1 设计完成后重新检查。*

| 原则 | 检查项 | 状态 | 说明 |
|------|--------|------|------|
| I. 独立库优先 | 功能以独立 crate 实现，有独立测试 | 通过 | 新增 `crates/gateway-entry`，单元/集成测试随 crate 交付 |
| II. 面向接口开发 | 逻辑依赖 trait，具体实现可替换 | 通过 | 定义 `EgressConnector` trait；入口依赖 trait；测试使用 fake egress |
| III. 测试驱动开发 | 先测后码，红-绿-重构 | 通过 | 按契约/验收场景先写失败测试 |
| IV. 回归测试保障 | 新增功能含回归测试，可重复执行 | 通过 | 覆盖 FR-001~FR-011 的回归用例 |
| 技术与安全约束 | Rust、数据最小化、边界校验、Fail Closed | 通过 | Rust stable；配置校验；不记录敏感内容；出口失败不回退直连 |
| 开发工作流 | 测试门禁、可追溯性 | 通过 | `cargo test -p gateway-entry` 门禁；quickstart 给出验收命令 |

**门禁结论（阶段 0 前）**：通过，无违反项。

## 项目结构

### 文档（本功能）

```text
specs/001-gateway-entry/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── gateway-entry-api.md
└── tasks.md             # 由 /speckit.tasks 创建
```

### 源代码（仓库根目录）

```text
Cargo.toml
crates/
├── gateway-entry/               # 本功能（独立库）
│   ├── Cargo.toml
│   ├── src/
│   │   ├── lib.rs               # 公共导出
│   │   ├── model.rs             # 配置/状态/错误模型
│   │   ├── validate.rs          # 配置校验
│   │   ├── egress.rs            # EgressConnector trait
│   │   ├── entry.rs             # GatewayEntry 生命周期与状态
│   │   └── proxy.rs             # HTTP 代理入口转发实现
│   └── tests/
│       ├── entry_forwarding.rs  # US1/US3 回归
│       └── entry_lifecycle.rs   # US2/边界回归
└── proxy-access/                # 既有遗留库（本期不作为依赖，后续可评估适配）
```

**结构决策**：新建 `crates/gateway-entry` 独立库；不依赖既有 `proxy-access`（避免把错误规格遗留代码耦合进新入口），但保留其作为后续可评估的 egress 适配候选。入口对出口仅依赖 `EgressConnector` trait。

## 阶段 0：研究（已决策）

见 [research.md](./research.md)。无遗留 NEEDS CLARIFICATION。

## 阶段 1：设计与契约

- 数据模型：见 [data-model.md](./data-model.md)
- 接口契约：见 [contracts/gateway-entry-api.md](./contracts/gateway-entry-api.md)
- 验收运行指南：见 [quickstart.md](./quickstart.md)

## 宪章检查（阶段 1 后复核）

| 原则 | 复核结果 |
|------|----------|
| I. 独立库优先 | 通过：单 crate、独立测试 |
| II. 面向接口开发 | 通过：`EgressConnector` trait 为唯一出口依赖 |
| III. 测试驱动开发 | 通过：quickstart/契约按红-绿-重构组织 |
| IV. 回归测试保障 | 通过：转发/Fail Closed/生命周期/并发均有回归场景 |
| 技术与安全约束 | 通过：输入校验、Fail Closed、数据最小化入模型与契约 |

**门禁结论（阶段 1 后）**：通过。

## 复杂度追踪

无宪章违反项。
