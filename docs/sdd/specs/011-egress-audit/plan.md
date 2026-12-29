# 实施计划：出口审计

**分支**：`011-egress-audit` | **日期**：2026-12-29 | **规格**：`/specs/011-egress-audit/spec.md`  
**输入**：来自 `/specs/011-egress-audit/spec.md` 的功能规格

## 摘要

实现 PRD EG-012“出口审计”最小切片：在 `gateway-entry` 中新增审计记录模型与有界内存存储（`AuditSink` trait + `InMemoryAuditStore`），在 allowlist 拒绝、策略拒绝、连接失败、转发成功等决策点记录结果；记录不含凭据/敏感载荷。提供可查询最近记录接口。

## 技术背景

**语言 / 版本**：Rust（stable，edition 2024）  
**主要依赖**：现有 workspace crates；标准库 `Mutex`/`VecDeque`；无新增依赖  
**存储**：进程内有界内存（VecDeque）  
**测试**：`cargo test -p gateway-entry`、`cargo test`  
**目标平台**：Linux  
**项目类型**：Rust workspace 现有 library crate 扩展  
**性能目标**：记录 O(1) 摊还；不阻塞转发主路径  
**约束**：不记录凭据/请求体/敏感头；有界淘汰；记录失败不影响转发结果  
**规模 / 范围**：`gateway-entry` 新增 `audit.rs` + proxy/entry 接入 + 测试

## 宪章检查

| 原则 | 检查 | 结论 |
|------|------|------|
| I. 独立库优先 | 审计模型/存储以独立模块实现，边界清晰；后续可抽 crate | 通过（最小模块，接口独立） |
| II. 面向接口开发 | `AuditSink` trait 抽象记录能力 | 通过 |
| III. 测试驱动开发（不可协商） | 先写审计回归测试 | 通过（实施阶段执行） |
| IV. 回归测试保障 | 放行/拒绝/失败/脱敏/上限回归 | 通过（实施阶段执行） |
| 技术与安全约束 | 不记录敏感信息；Fail Closed 不变 | 通过 |

**门禁结果（设计前）**：通过，无违反项。

## 项目结构

### 文档（本功能）

```text
specs/011-egress-audit/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── egress-audit-contract.md
└── tasks.md
```

### 源代码

```text
crates/gateway-entry/
├── src/
│   ├── audit.rs                        # 新增：审计模型/trait/内存存储
│   ├── lib.rs                          # 导出
│   ├── entry.rs                        # 持有 audit sink
│   ├── model.rs                        # 配置接入（可选）
│   └── proxy.rs                        # 决策点记录
└── tests/
    └── audit.rs                        # 新增回归测试
```

## 复杂度追踪

无宪章违反项。
