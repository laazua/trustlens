# 实施计划：出口健康检查

**分支**：`012-egress-health-check` | **日期**：2026-12-29 | **规格**：`/specs/012-egress-health-check/spec.md`  
**输入**：来自 `/specs/012-egress-health-check/spec.md` 的功能规格

## 摘要

实现 PRD EG-006“出口健康检查”最小切片：新增独立库 `crates/egress-health`（或最小模块；此处采用独立 crate 以利 EG-007 复用），定义 `EgressHealthProbe` trait、健康状态/结果模型、按需检查与最近状态查询；不含后台调度与自动切换。

## 技术背景

**语言 / 版本**：Rust（stable，edition 2024）  
**主要依赖**：标准库 + tokio（async trait/测试）；无新增外部依赖  
**存储**：进程内内存（HashMap）  
**测试**：`cargo test -p egress-health`、`cargo test`  
**目标平台**：Linux  
**项目类型**：Rust workspace 新增 library crate  
**性能目标**：按需检查；单出口检查不阻塞其他  
**约束**：不泄露凭据；超时/失败判不健康（Fail Closed）；接口化探测  
**规模 / 范围**：新 crate + workspace 注册 + 单测

## 宪章检查

| 原则 | 检查 | 结论 |
|------|------|------|
| I. 独立库优先 | 新增 `crates/egress-health` 独立库与测试 | 通过 |
| II. 面向接口开发 | `EgressHealthProbe` trait | 通过 |
| III. 测试驱动开发（不可协商） | 先写失败测试 | 通过（实施阶段执行） |
| IV. 回归测试保障 | 健康/不健康/超时/隔离/未知查询回归 | 通过（实施阶段执行） |
| 技术与安全约束 | 不泄露凭据；Fail Closed | 通过 |

**门禁结果（设计前）**：通过。

## 项目结构

### 文档（本功能）

```text
specs/012-egress-health-check/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── egress-health-contract.md
└── tasks.md
```

### 源代码

```text
crates/egress-health/
├── Cargo.toml
└── src/
    ├── lib.rs
    ├── model.rs
    ├── probe.rs
    └── checker.rs

Cargo.toml  # workspace 成员注册
```

## 复杂度追踪

无宪章违反项。
