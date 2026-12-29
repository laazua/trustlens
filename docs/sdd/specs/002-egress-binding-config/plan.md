# 实施计划：出口绑定配置模型

**分支**：`002-egress-binding-config` | **日期**：2026-12-28 | **规格**：`/specs/002-egress-binding-config/spec.md`  
**输入**：来自 `/specs/002-egress-binding-config/spec.md` 的功能规格

## 摘要

交付一个独立的 `egress-binding` 库，提供出口绑定配置模型（`id/kind/endpoint/enabled`）、配置校验与按 `id` 选择能力。该库不依赖 `gateway-entry`，不负责真实网络连接；`gateway-entry` 后续可通过适配层消费该模型。本期范围仅覆盖模型/校验/选择（对应 FR-001~FR-008），不包含按 Domain 策略、轮换、健康检查或多协议连通。

## 技术背景

**语言 / 版本**：Rust（stable，edition 2024）  
**主要依赖**：`thiserror`（错误类型）、`url`（端点格式校验）；开发依赖仅标准 `cargo test`  
**存储**：N/A（内存配置模型，不绑定持久化格式）  
**测试**：`cargo test -p egress-binding`（单元测试 + 集成/契约式测试）  
**目标平台**：Linux（开发/CI 环境），库本身跨平台  
**项目类型**：Rust workspace 中的独立 library crate  
**性能目标**：配置校验与按 id 选择为 O(n)（n=绑定数量），本期规模下无可感知开销  
**约束**：Fail Closed；不记录敏感元数据；不依赖具体网络实现；不引入与 `gateway-entry` 的编译依赖  
**规模 / 范围**：单 crate、4-6 个源文件、小型测试集；仅 `http_proxy` 类型

## 宪章检查

*门禁：阶段 0 研究前通过；阶段 1 设计后复核通过。*

| 原则 | 检查 | 结论 |
|------|------|------|
| I. 独立库优先 | 新增 `crates/egress-binding` 独立 crate，自带单元测试，不与 `gateway-entry` 互相依赖 | 通过 |
| II. 面向接口开发 | 定义 `BindingResolver` trait 表达“按 id 选择绑定”能力；校验/选择逻辑面向模型与 trait，不绑定网关具体类型 | 通过 |
| III. 测试驱动开发（不可协商） | 任务将按红-绿-重构组织：先写失败测试（校验/选择/边界）再实现 | 通过（实施阶段执行） |
| IV. 回归测试保障 | 非法配置、重复 id、禁用绑定、嵌入凭据、未知 id 等边界均有回归测试 | 通过（实施阶段执行） |
| 技术与安全约束 | Rust stable；Fail Closed；错误信息仅定位字段/原因，不回显凭据；无敏感日志 | 通过 |

**门禁结果（设计前）**：通过，无违反项。

## 项目结构

### 文档（本功能）

```text
specs/002-egress-binding-config/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── egress-binding-api.md
└── tasks.md             # 由 /speckit.tasks 生成，本命令不创建
```

### 源代码（仓库根目录）

```text
Cargo.toml                                # workspace members 增加 crates/egress-binding

crates/egress-binding/
├── Cargo.toml
├── src/
│   ├── lib.rs                            # 模块导出与公共 API
│   ├── model.rs                          # EgressBinding/EgressKind/EgressBindingsConfig
│   ├── error.rs                          # BindingConfigError/BindingSelectionError
│   ├── validate.rs                       # 配置校验规则
│   └── resolver.rs                       # BindingResolver trait + 默认按 id 解析实现
└── tests/
    ├── config_validation.rs              # 配置校验契约测试
    └── binding_selection.rs              # 按 id 选择契约测试
```

**结构决策**：采用单一独立库 crate。`gateway-entry` 保持不变，本期不做接线（避免跨 crate 行为变更）；后续集成通过适配层将 `egress-binding::EgressBinding` 映射到 `gateway-entry::EgressBinding`，不反向依赖。

## 复杂度追踪

无宪章违反项。
