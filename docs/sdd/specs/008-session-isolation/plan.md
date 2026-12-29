# 实施计划：会话隔离

**分支**：`008-session-isolation` | **日期**：2026-12-29 | **规格**：`/specs/008-session-isolation/spec.md`  
**输入**：来自 `/specs/008-session-isolation/spec.md` 的功能规格

## 摘要

补齐 PRD TI-003“会话隔离”的可验证契约：在现有 `gateway-entry` 按连接独立处理的基础上，明确会话上下文（Session Context）边界，并补齐回归测试覆盖并发不串线、失败隔离、会话结束后可新建、容量不足 Fail Closed（失败即关闭）。不新增 crate；仅在 `gateway-entry` 做最小代码/测试加固。

## 技术背景

**语言 / 版本**：Rust（stable，edition 2024）  
**主要依赖**：`gateway-entry` 现有 tokio/net/io 实现；无新增依赖  
**存储**：N/A  
**测试**：`cargo test -p gateway-entry`、`cargo test`  
**目标平台**：Linux  
**项目类型**：Rust workspace 现有 library crate 扩展  
**性能目标**：会话隔离不引入额外共享锁竞争；按连接 O(1) 上下文创建  
**约束**：不共享会话间上游连接/缓冲/路由结果；失败仅影响当前会话；容量不足明确拒绝；不泄露敏感凭据  
**规模 / 范围**：主要新增 `crates/gateway-entry/tests/session_isolation.rs`，必要时最小调整 `crates/gateway-entry/src/entry.rs`/`proxy.rs`

## 宪章检查

*门禁：阶段 0 研究前通过；阶段 1 设计后复核通过。*

| 原则 | 检查 | 结论 |
|------|------|------|
| I. 独立库优先 | 在现有 `gateway-entry` 内最小扩展并补独立测试；行为边界已由 crate 对外契约承载 | 通过（最小扩展既有库） |
| II. 面向接口开发 | 继续依赖 `EgressConnector` trait；会话处理不引入具体出口类型耦合 | 通过 |
| III. 测试驱动开发（不可协商） | 先写会话隔离失败/回归测试再做必要代码调整 | 通过（实施阶段执行） |
| IV. 回归测试保障 | 新增 session isolation 回归；保留既有 entry/domain/leak 回归 | 通过（实施阶段执行） |
| 技术与安全约束 | 不记录凭据；Fail Closed；不跨会话共享状态 | 通过 |

**门禁结果（设计前）**：通过，无违反项。

## 项目结构

### 文档（本功能）

```text
specs/008-session-isolation/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── session-isolation-contract.md
└── tasks.md
```

### 源代码（仓库根目录）

```text
crates/gateway-entry/
├── src/
│   ├── entry.rs                        # 必要时最小加固（会话上下文边界注释/结构）
│   └── proxy.rs                        # 必要时最小加固
└── tests/
    └── session_isolation.rs            # 新增会话隔离回归测试
```

**结构决策**：不新增 crate；以回归测试合同化现有 per-connection 隔离行为，必要时做最小代码加固。

## 复杂度追踪

无宪章违反项。
