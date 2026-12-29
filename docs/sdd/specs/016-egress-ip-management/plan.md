# 实施计划：出口 IP 管理

**分支**：`016-egress-ip-management` | **日期**：2026-12-29 | **规格**：`/specs/016-egress-ip-management/spec.md`  
**输入**：来自 `/specs/016-egress-ip-management/spec.md` 的功能规格

## 摘要

实现 PRD EG-002 最小切片：在现有 `crates/egress-binding` 中新增出口节点记录管理（`NodeRecord`/`NodeStatus`/`EgressNodeRegistry`），支持登记、校验（含出口 IP 格式）、按标识查询/列出、拒绝重复、状态更新；非法输入 Fail Closed（失败即关闭）。不改造转发路径，不引入实测探测。

## 技术背景

**语言 / 版本**：Rust（stable，edition 2024）  
**主要依赖**：标准库（`std::net::IpAddr`、`BTreeMap`）；复用 crate 内既有错误风格  
**存储**：N/A（进程内内存）  
**测试**：`cargo test -p egress-binding`、`cargo test`  
**目标平台**：Linux  
**项目类型**：Rust workspace library（扩展现有 crate）  
**性能目标**：小规模节点内存管理  
**约束**：Fail Closed；不泄露敏感凭据；不破坏现有 API；TDD  
**规模 / 范围**：`egress-binding` 新增 registry 模块 + 测试

## 宪章检查

| 原则 | 检查 | 结论 |
|------|------|------|
| I. 独立库优先 | 扩展现有独立库 `crates/egress-binding`，职责一致（出口绑定/节点信息） | 通过 |
| II. 面向接口开发 | 以清晰结构体/方法暴露；错误类型显式 | 通过 |
| III. 测试驱动开发（不可协商） | 先写失败测试 | 通过（实施阶段执行） |
| IV. 回归测试保障 | 登记/校验/重复/查询/状态更新回归 | 通过（实施阶段执行） |
| 技术与安全约束 | Fail Closed；不记录凭据明文 | 通过 |

**门禁结果（设计前）**：通过。

## 项目结构

### 文档（本功能）

```text
specs/016-egress-ip-management/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── egress-ip-management-contract.md
└── tasks.md
```

### 源代码

```text
crates/egress-binding/src/
├── lib.rs       # 导出 registry
├── model.rs     # 现有（不破坏）
├── validate.rs  # 现有（不破坏）
├── error.rs     # 增补 registry 错误
└── registry.rs  # 新增：NodeRecord/NodeStatus/EgressNodeRegistry

crates/egress-binding/tests/
└── registry.rs  # 新增回归测试
```

## 复杂度追踪

无宪章违反项。
