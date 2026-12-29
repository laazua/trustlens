# 实施计划：入口与出口绑定模型集成

**分支**：`003-entry-binding-adapter` | **日期**：2026-12-28 | **规格**：`/specs/003-entry-binding-adapter/spec.md`  
**输入**：来自 `/specs/003-entry-binding-adapter/spec.md` 的功能规格

## 摘要

对 `gateway-entry` 做小步集成：新增对 `egress-binding` crate 的依赖，将出口绑定校验委托给 `egress-binding`（统一权威规则），并提供从 `egress-binding::EgressBinding` 到入口配置的适配入口。保留 `gateway-entry` 现有公共配置类型与行为，确保既有测试零回归。

## 技术背景

**语言 / 版本**：Rust（stable，edition 2024）  
**主要依赖**：现有 `gateway-entry` 依赖 + 新增 workspace 依赖 `egress-binding`  
**存储**：N/A  
**测试**：`cargo test -p gateway-entry`（既有回归 + 新增集成测试）、`cargo test -p egress-binding`、全工作区 `cargo test`  
**目标平台**：Linux（开发/CI 环境）  
**项目类型**：Rust workspace 多 crate（库集成）  
**性能目标**：配置校验仍为 O(n)（n=绑定数量/本次为 1），无可感知影响  
**约束**：保持 `gateway-entry` 现有公开 API 可用；Fail Closed；不回显凭据；不引入网络行为变化  
**规模 / 范围**：修改 `crates/gateway-entry/`（Cargo.toml、model/validate/lib、测试），不修改 `egress-binding` 业务语义

## 宪章检查

*门禁：阶段 0 研究前通过；阶段 1 设计后复核通过。*

| 原则 | 检查 | 结论 |
|------|------|------|
| I. 独立库优先 | `egress-binding` 仍为独立库；`gateway-entry` 作为独立库通过依赖消费，不合并为一个 crate | 通过 |
| II. 面向接口开发 | 入口仍依赖 `EgressConnector` trait；绑定选择能力由 `egress-binding::BindingResolver` trait 提供；集成通过适配/转换而非复制逻辑 | 通过 |
| III. 测试驱动开发（不可协商） | 先补失败回归/集成测试（禁用绑定拒绝、统一校验语义、适配入口），再改实现 | 通过（实施阶段执行） |
| IV. 回归测试保障 | 既有 gateway-entry 全套测试必须保持通过；新增集成回归测试 | 通过（实施阶段执行） |
| 技术与安全约束 | 不泄露凭据；Fail Closed；仅入口配置/校验路径变更，不触碰网络数据面 | 通过 |

**门禁结果（设计前）**：通过，无违反项。

## 项目结构

### 文档（本功能）

```text
specs/003-entry-binding-adapter/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── entry-binding-adapter-contract.md
└── tasks.md             # 由 /speckit.tasks 生成，本命令不创建
```

### 源代码（仓库根目录）

```text
crates/gateway-entry/
├── Cargo.toml                            # 新增对 egress-binding 的依赖
├── src/
│   ├── lib.rs                            # 导出适配入口
│   ├── model.rs                          # 保留现有类型 + 增加从 egress-binding 的适配构造/转换
│   └── validate.rs                       # 出口绑定校验委托给 egress-binding
└── tests/
    ├── entry_lifecycle.rs                # 既有 + 新增集成回归
    └── entry_forwarding.rs               # 既有回归保持

crates/egress-binding/                    # 不改业务语义（仅作为权威依赖）
```

**结构决策**：保持两 crate 边界；以 `gateway-entry -> egress-binding` 的单向依赖实现集成。`gateway-entry` 保留现有配置类型以兼容既有调用点，校验规则委托给 `egress-binding`，消除重复校验逻辑。

## 复杂度追踪

无宪章违反项。
