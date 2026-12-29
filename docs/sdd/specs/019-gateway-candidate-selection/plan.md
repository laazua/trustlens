# 实施计划：网关候选出口选择接线

**分支**：`019-gateway-candidate-selection` | **日期**：2026-12-29 | **规格**：`/specs/019-gateway-candidate-selection/spec.md`  
**输入**：来自 `/specs/019-gateway-candidate-selection/spec.md` 的功能规格

## 摘要

最小接线：在 `gateway-entry` 增加 `CandidateSelector` trait 与可选注入点；在构建转发候选后应用选择器；空结果 Fail Closed（失败即关闭）。不改变默认行为，不引入新配置格式。

## 技术背景

**语言 / 版本**：Rust（stable，edition 2024）  
**主要依赖**：现有 `gateway-entry`、`domain-egress-policy`  
**存储**：N/A  
**测试**：`cargo test -p gateway-entry`、`cargo test`  
**目标平台**：Linux  
**项目类型**：Rust workspace library（扩展现有 crate）  
**约束**：不破坏既有行为；Fail Closed；不绕过安全判定；TDD  

## 宪章检查

| 原则 | 检查 | 结论 |
|------|------|------|
| I. 独立库优先 | 扩展现有 `gateway-entry` 边界内接线 | 通过 |
| II. 面向接口开发 | `CandidateSelector` trait | 通过 |
| III. 测试驱动开发（不可协商） | 先写失败测试 | 通过（实施阶段执行） |
| IV. 回归测试保障 | 新增 + 既有回归 | 通过 |

## 项目结构

```text
specs/019-gateway-candidate-selection/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/candidate-selection-contract.md
└── tasks.md

crates/gateway-entry/src/
├── model.rs   # CandidateSelector trait + config 字段
├── proxy.rs   # 接线点
└── entry.rs   # 无需改或小改（透传 config）
crates/gateway-entry/tests/candidate_selection.rs
```

## 复杂度追踪

无宪章违反项。
