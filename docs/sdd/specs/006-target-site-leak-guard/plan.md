# 实施计划：目标站点信息泄露防护

**分支**：`006-target-site-leak-guard` | **日期**：2026-12-28 | **规格**：`/specs/006-target-site-leak-guard/spec.md`  
**输入**：来自 `/specs/006-target-site-leak-guard/spec.md` 的功能规格

## 摘要

在 `gateway-entry` 的 HTTP 代理转发路径中增加请求头净化（Header Sanitization）：按大小写不敏感规则剥离已知身份泄露头与代理控制头，保留业务头与 body，并确保 CONNECT 隧道不注入额外信息。以最小改动在现有 `proxy.rs` 实现，TDD 覆盖回归。

## 技术背景

**语言 / 版本**：Rust（stable，edition 2024）  
**主要依赖**：现有 `gateway-entry`（tokio）；无新增依赖  
**存储**：N/A  
**测试**：`cargo test -p gateway-entry`、`cargo test`  
**目标平台**：Linux  
**项目类型**：Rust workspace 现有 library crate 扩展  
**性能目标**：按请求头数量线性扫描，开销可忽略  
**约束**：不破坏业务头/body；CONNECT 不解密不注入；Fail Closed 不适用（本功能为净化而非路由）；默认保留未知头  
**规模 / 范围**：修改 `crates/gateway-entry/src/proxy.rs`，新增/更新测试

## 宪章检查

*门禁：阶段 0 研究前通过；阶段 1 设计后复核通过。*

| 原则 | 检查 | 结论 |
|------|------|------|
| I. 独立库优先 | 在现有 `gateway-entry` 内最小扩展；净化逻辑可作为独立函数测试 | 通过 |
| II. 面向接口开发 | 净化函数为纯函数边界，便于测试与替换 | 通过 |
| III. 测试驱动开发（不可协商） | 先写失败测试再实现 | 通过（实施阶段执行） |
| IV. 回归测试保障 | 新增泄露头剥离/保留/CONNECT 回归，保留现有测试 | 通过（实施阶段执行） |
| 技术与安全约束 | 不记录敏感头内容；不新增外部输入信任 | 通过 |

**门禁结果（设计前）**：通过，无违反项。

## 项目结构

### 文档（本功能）

```text
specs/006-target-site-leak-guard/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── header-sanitization-contract.md
└── tasks.md
```

### 源代码（仓库根目录）

```text
crates/gateway-entry/
├── src/
│   └── proxy.rs                        # 增加 should_strip_header / 净化逻辑
└── tests/
    ├── domain_routing.rs               # 既有回归保持通过
    ├── entry_forwarding.rs             # 既有回归保持通过
    └── leak_guard.rs                   # 新增泄露防护契约测试
```

**结构决策**：不新增 crate；在 `proxy.rs` 内增加纯函数与最小接线。

## 复杂度追踪

无宪章违反项。
