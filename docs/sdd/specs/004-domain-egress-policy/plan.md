# 实施计划：按 Domain 绑定出口策略

**分支**：`004-domain-egress-policy` | **日期**：2026-12-28 | **规格**：`/specs/004-domain-egress-policy/spec.md`  
**输入**：来自 `/specs/004-domain-egress-policy/spec.md` 的功能规格

## 摘要

新增独立 `domain-egress-policy` 库，提供 Domain 出口策略模型、校验与确定性解析能力。支持精确匹配与简单通配/后缀匹配（`*.example.com`），按“精确 > 更具体后缀 > 默认出口”解析；未命中且无默认出口时 Fail Closed。策略仅引用出口绑定 `id`（字符串），不依赖 `gateway-entry` 或网络连通实现。

## 技术背景

**语言 / 版本**：Rust（stable，edition 2024）  
**主要依赖**：`thiserror`（错误类型）；无网络/异步依赖  
**存储**：N/A（内存策略模型）  
**测试**：`cargo test -p domain-egress-policy`  
**目标平台**：Linux（开发/CI 环境），库本身跨平台  
**项目类型**：Rust workspace 独立 library crate  
**性能目标**：规则解析 O(n)（n=规则数），本期规模可忽略  
**约束**：Fail Closed；不直连/不回退任意出口；不使用正则；确定性优先级；不泄露敏感信息  
**规模 / 范围**：1 个新 crate，模型+校验+解析+测试；不接入 `gateway-entry` 数据面

## 宪章检查

*门禁：阶段 0 研究前通过；阶段 1 设计后复核通过。*

| 原则 | 检查 | 结论 |
|------|------|------|
| I. 独立库优先 | 新增 `crates/domain-egress-policy` 独立 crate，自带单元测试 | 通过 |
| II. 面向接口开发 | 定义 `DomainPolicyResolver` trait 暴露解析能力；实现面向模型与 trait | 通过 |
| III. 测试驱动开发（不可协商） | 任务按红-绿-重构组织，先失败测试后实现 | 通过（实施阶段执行） |
| IV. 回归测试保障 | 覆盖精确/通配/默认/未命中/冲突/非法模式/大小写边界 | 通过（实施阶段执行） |
| 技术与安全约束 | Fail Closed；无敏感日志；纯策略逻辑无外部输入副作用 | 通过 |

**门禁结果（设计前）**：通过，无违反项。

## 项目结构

### 文档（本功能）

```text
specs/004-domain-egress-policy/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── domain-egress-policy-api.md
└── tasks.md             # 由 /speckit.tasks 生成，本命令不创建
```

### 源代码（仓库根目录）

```text
Cargo.toml                                # workspace members 增加 crates/domain-egress-policy

crates/domain-egress-policy/
├── Cargo.toml
├── src/
│   ├── lib.rs                            # 模块导出与公共 API
│   ├── model.rs                          # 规则/策略/解析结果模型
│   ├── error.rs                          # 配置/解析错误
│   ├── validate.rs                       # 策略校验
│   └── resolver.rs                       # DomainPolicyResolver trait + 默认解析实现
└── tests/
    ├── policy_validation.rs              # 策略校验契约测试
    └── policy_resolution.rs              # Domain 解析契约测试
```

**结构决策**：单一独立库 crate。仅引用 `egress_binding_id` 字符串，不依赖 `egress-binding` crate；后续由集成层保证 id 对应真实绑定。

## 复杂度追踪

无宪章违反项。
