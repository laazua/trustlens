# 实施计划：出口轮换

**分支**：`015-egress-rotation` | **日期**：2026-12-29 | **规格**：`/specs/015-egress-rotation/spec.md`  
**输入**：来自 `/specs/015-egress-rotation/spec.md` 的功能规格

## 摘要

实现 PRD EG-005 最小切片：新增独立 crate `crates/egress-rotation`，提供 `RotationPolicy` trait 与默认 `RoundRobinRotation`（循环轮换）实现，基于候选池返回轮换决策；空池 Fail Closed（失败即关闭）。不自动接入转发路径。

## 技术背景

**语言 / 版本**：Rust（stable，edition 2024）  
**主要依赖**：标准库（`AtomicUsize`）无新增外部依赖  
**存储**：N/A（进程内状态）  
**测试**：`cargo test -p egress-rotation`、`cargo test`  
**目标平台**：Linux  
**项目类型**：Rust workspace 新增 library crate  
**性能目标**：O(1) 选择  
**约束**：确定性；Fail Closed；无敏感信息；TDD；接口抽象  
**规模 / 范围**：新 crate + workspace 注册 + 单测

## 宪章检查

| 原则 | 检查 | 结论 |
|------|------|------|
| I. 独立库优先 | 新增 `crates/egress-rotation` | 通过 |
| II. 面向接口开发 | `RotationPolicy` trait | 通过 |
| III. 测试驱动开发（不可协商） | 先写失败测试 | 通过（实施阶段执行） |
| IV. 回归测试保障 | 轮换/空池/单候选/替换回归 | 通过（实施阶段执行） |
| 技术与安全约束 | Fail Closed；不泄露敏感信息 | 通过 |

**门禁结果（设计前）**：通过。

## 项目结构

### 文档（本功能）

```text
specs/015-egress-rotation/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── egress-rotation-contract.md
└── tasks.md
```

### 源代码

```text
crates/egress-rotation/
├── Cargo.toml
└── src/
    ├── lib.rs
    ├── model.rs
    └── policy.rs

Cargo.toml  # workspace 成员注册
```

## 复杂度追踪

无宪章违反项。
