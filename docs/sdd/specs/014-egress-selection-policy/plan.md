# 实施计划：出口选择策略

**分支**：`014-egress-selection-policy` | **日期**：2026-12-29 | **规格**：`/specs/014-egress-selection-policy/spec.md`  
**输入**：来自 `/specs/014-egress-selection-policy/spec.md` 的功能规格

## 摘要

实现 PRD EG-004 最小切片：在 `domain-egress-policy` 中新增 `EgressSelector`（出口选择器）trait、`SelectionRequest`/`SelectionResult`，将现有域名规则匹配能力以“有序候选出口列表”形式暴露；无匹配/空候选 Fail Closed（失败即关闭）。保持现有 `resolve()` 兼容，为后续自动分配/成本/探测扩展预留接口。

## 技术背景

**语言 / 版本**：Rust（stable，edition 2024）  
**主要依赖**：现有 `domain-egress-policy` crate，无新增外部依赖  
**存储**：N/A  
**测试**：`cargo test -p domain-egress-policy`、`cargo test`  
**目标平台**：Linux  
**项目类型**：Rust workspace library（扩展现有 crate）  
**性能目标**：纯内存规则匹配  
**约束**：确定性；Fail Closed；不泄露敏感信息；不破坏现有 API；TDD  
**规模 / 范围**：`domain-egress-policy` 模型/trait/实现 + 测试

## 宪章检查

| 原则 | 检查 | 结论 |
|------|------|------|
| I. 独立库优先 | 在现有独立库 `domain-egress-policy` 内扩展 | 通过 |
| II. 面向接口开发 | `EgressSelector` trait | 通过 |
| III. 测试驱动开发（不可协商） | 先写失败测试 | 通过（实施阶段执行） |
| IV. 回归测试保障 | 命中/无匹配/空候选/接口替换回归 | 通过（实施阶段执行） |
| 技术与安全约束 | Fail Closed；不泄露敏感信息 | 通过 |

**门禁结果（设计前）**：通过。

## 项目结构

### 文档（本功能）

```text
specs/014-egress-selection-policy/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── egress-selection-contract.md
└── tasks.md
```

### 源代码

```text
crates/domain-egress-policy/src/
├── lib.rs        # 导出新类型
├── model.rs      # SelectionRequest/SelectionResult
├── selector.rs   # EgressSelector trait + DomainEgressPolicy impl
└── error.rs      # 复用现有错误

crates/domain-egress-policy/tests/
└── selection.rs  # 新增回归测试
```

## 复杂度追踪

无宪章违反项。
