# 实施计划：Kill Switch（断连阻断）

**分支**：`009-kill-switch` | **日期**：2026-12-29 | **规格**：`/specs/009-kill-switch/spec.md`  
**输入**：来自 `/specs/009-kill-switch/spec.md` 的功能规格

## 摘要

补齐 PRD EG-008“Kill Switch（断连阻断）”最小可交付契约：在 `gateway-entry` 转发路径中明确“隧道不可用即阻断、禁止非授权直连”的策略边界；默认安全（等效始终启用）。以回归测试合同化隧道建立失败、并发失败、失败后恢复（隧道恢复后可正常转发）等场景；不引入直连回退路径，不新增 crate。

## 技术背景

**语言 / 版本**：Rust（stable，edition 2024）  
**主要依赖**：现有 `gateway-entry`、`domain-egress-policy`、`egress-binding`、tokio；无新增依赖  
**存储**：N/A  
**测试**：`cargo test -p gateway-entry`、`cargo test`  
**目标平台**：Linux  
**项目类型**：Rust workspace 现有 library crate 扩展  
**性能目标**：无额外热路径开销（仅现有错误分支）  
**约束**：不得直连目标；隧道失败必须 Fail Closed（失败即关闭）；错误不含敏感凭据；默认安全  
**规模 / 范围**：主要新增 `crates/gateway-entry/tests/kill_switch.rs`，必要时最小调整 `crates/gateway-entry/src/proxy.rs`/`entry.rs`/`model.rs`

## 宪章检查

*门禁：阶段 0 研究前通过；阶段 1 设计后复核通过。*

| 原则 | 检查 | 结论 |
|------|------|------|
| I. 独立库优先 | 在现有 `gateway-entry` 内最小扩展并补独立测试 | 通过（最小扩展既有库） |
| II. 面向接口开发 | 继续通过 `EgressConnector` trait 表达隧道能力；不引入具体出口类型 | 通过 |
| III. 测试驱动开发（不可协商） | 先写 Kill Switch 回归测试再做必要加固 | 通过（实施阶段执行） |
| IV. 回归测试保障 | 新增 kill switch 回归；保留既有回归 | 通过（实施阶段执行） |
| 技术与安全约束 | 默认 Fail Closed；不直连；不泄露凭据 | 通过 |

**门禁结果（设计前）**：通过，无违反项。

## 项目结构

### 文档（本功能）

```text
specs/009-kill-switch/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── kill-switch-contract.md
└── tasks.md
```

### 源代码（仓库根目录）

```text
crates/gateway-entry/
├── src/
│   ├── entry.rs                        # 必要时最小调整
│   ├── proxy.rs                        # 必要时最小调整（保持无直连）
│   └── model.rs                        # 必要时补充策略字段/默认
└── tests/
    └── kill_switch.rs                  # 新增 Kill Switch 回归测试
```

**结构决策**：不新增 crate；以现有 Fail Closed 路径为基础，补齐显式契约与回归测试。

## 复杂度追踪

无宪章违反项。
