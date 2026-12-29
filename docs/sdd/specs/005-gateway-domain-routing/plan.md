# 实施计划：网关入口按 Domain 路由出口

**分支**：`005-gateway-domain-routing` | **日期**：2026-12-28 | **规格**：`/specs/005-gateway-domain-routing/spec.md`  
**输入**：来自 `/specs/005-gateway-domain-routing/spec.md` 的功能规格

## 摘要

将 `domain-egress-policy` 接入 `gateway-entry` 请求路径：按请求目标 Domain 解析策略，选择对应出口绑定的连接器转发；未命中、Domain 非法、绑定缺失/禁用/连接失败时 Fail Closed。保持 CONNECT 与普通 HTTP 代理两种形态及现有生命周期/并发语义。

## 技术背景

**语言 / 版本**：Rust（stable，edition 2024）  
**主要依赖**：`tokio`、`thiserror`、`url`；复用 workspace 内 `domain-egress-policy`、`egress-binding`  
**存储**：N/A（内存配置）  
**测试**：`cargo test -p gateway-entry`、`cargo test`  
**目标平台**：Linux  
**项目类型**：Rust workspace library crate（修改现有 `gateway-entry`）  
**性能目标**：按请求 O(r) 规则解析（r=规则数），本期规模可忽略  
**约束**：Fail Closed；不直连/不回退任意出口；保持现有入口行为；TDD + 回归测试  
**规模 / 范围**：修改 `crates/gateway-entry`（config/model/validate/proxy/entry）+ 测试；不新增 crate

## 宪章检查

*门禁：阶段 0 研究前通过；阶段 1 设计后复核通过。*

| 原则 | 检查 | 结论 |
|------|------|------|
| I. 独立库优先 | 复用现有独立库 `gateway-entry`/`domain-egress-policy`/`egress-binding`；不新建不必要 crate | 通过 |
| II. 面向接口开发 | 策略解析依赖 `DomainPolicyResolver` trait；出口连接依赖 `EgressConnector` trait；注册表按 id 查找 | 通过 |
| III. 测试驱动开发（不可协商） | 先写失败回归测试，再改实现 | 通过（实施阶段执行） |
| IV. 回归测试保障 | 覆盖路由命中、未命中、绑定缺失/不可用、CONNECT/HTTP、既有生命周期/并发 | 通过（实施阶段执行） |
| 技术与安全约束 | Fail Closed；不记录敏感明文；边界校验（Domain/绑定/配置） | 通过 |

**门禁结果（设计前）**：通过，无违反项。

## 项目结构

### 文档（本功能）

```text
specs/005-gateway-domain-routing/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── gateway-domain-routing-contract.md
└── tasks.md             # 由 /speckit.tasks 生成
```

### 源代码（仓库根目录）

```text
crates/gateway-entry/
├── Cargo.toml                          # 新增 domain-egress-policy 依赖
├── src/
│   ├── lib.rs                          # 导出新配置/注册表类型
│   ├── model.rs                        # RoutedGatewayEntryConfig / EgressBindingRegistry / 路由错误
│   ├── validate.rs                     # 校验策略+绑定集合+引用完整性
│   ├── entry.rs                        # 持有 connectors map + policy，按请求路由
│   ├── proxy.rs                        # 提取 Domain、解析策略、选择 connector、Fail Closed
│   └── egress.rs                       # 保持 EgressConnector trait（不变）
└── tests/
    ├── entry_lifecycle.rs              # 更新为路由配置，保留生命周期回归
    ├── entry_forwarding.rs             # 更新为路由配置，保留转发回归
    └── domain_routing.rs               # 新增 Domain 路由/Fail Closed 契约测试
```

**结构决策**：不新增 crate；在 `gateway-entry` 内最小扩展。`EgressConnector` trait 签名保持不变；通过 `HashMap<String, Arc<C>>` 注册表按 id 选择 connector（同一 connector 类型，不同实例）。

## 复杂度追踪

无宪章违反项。
