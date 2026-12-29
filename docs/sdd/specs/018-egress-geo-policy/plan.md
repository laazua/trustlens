# 实施计划：地理位置策略

**分支**：`018-egress-geo-policy` | **日期**：2026-12-29 | **规格**：`/specs/018-egress-geo-policy/spec.md`  
**输入**：来自 `/specs/018-egress-geo-policy/spec.md` 的功能规格

## 摘要

实现 PRD EG-009 最小切片：新增独立 crate `crates/egress-geo-policy`，提供 `GeoSelector` trait、`GeoNode`/`GeoRule`/`GeoSelection` 模型与默认匹配实现；按国家/区域筛选候选；无匹配/非法规则 Fail Closed。无 GeoIP/外部库。

## 技术背景

**语言 / 版本**：Rust（stable，edition 2024）  
**主要依赖**：无（标准库）  
**存储**：N/A  
**测试**：`cargo test -p egress-geo-policy`、`cargo test`  
**目标平台**：Linux  
**项目类型**：Rust workspace 新增 library crate  
**约束**：确定性；Fail Closed；无敏感信息；TDD；接口抽象  
**规模 / 范围**：新 crate + workspace 注册 + 单测

## 宪章检查

| 原则 | 检查 | 结论 |
|------|------|------|
| I. 独立库优先 | 新增 `crates/egress-geo-policy` | 通过 |
| II. 面向接口开发 | `GeoSelector` trait | 通过 |
| III. 测试驱动开发（不可协商） | 先写失败测试 | 通过（实施阶段执行） |
| IV. 回归测试保障 | 匹配/无匹配/非法/替换回归 | 通过（实施阶段执行） |
| 技术与安全约束 | Fail Closed；不泄露敏感信息 | 通过 |

## 项目结构

```text
specs/018-egress-geo-policy/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/geo-policy-contract.md
└── tasks.md

crates/egress-geo-policy/
├── Cargo.toml
└── src/{lib.rs,model.rs,selector.rs}
Cargo.toml
```

## 复杂度追踪

无宪章违反项。
