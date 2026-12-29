# 实施计划：出口白名单

**分支**：`010-egress-allowlist` | **日期**：2026-12-29 | **规格**：`/specs/010-egress-allowlist/spec.md`  
**输入**：来自 `/specs/010-egress-allowlist/spec.md` 的功能规格

## 摘要

实现 PRD EG-010“出口白名单”最小切片：在 `domain-egress-policy` 中新增域名级白名单模型/校验/匹配（复用现有域名规范化与 `*.example.com` 后缀匹配语义），在 `gateway-entry` 转发前增加白名单判定；未命中默认拒绝（Fail Closed），拒绝时不建立上游连接。保持向后兼容：未配置 allowlist 时保持现有行为。

## 技术背景

**语言 / 版本**：Rust（stable，edition 2024）  
**主要依赖**：现有 workspace crates；无新增依赖  
**存储**：N/A  
**测试**：`cargo test -p domain-egress-policy`、`cargo test -p gateway-entry`、`cargo test`  
**目标平台**：Linux  
**项目类型**：Rust workspace library crates 扩展  
**性能目标**：规则线性匹配（规则量小）  
**约束**：未命中拒绝；不转发不直连；错误不含敏感信息；域名规范化一致  
**规模 / 范围**：`domain-egress-policy` 新增 allowlist 模块 + `gateway-entry` 配置/校验/转发前检查 + 测试

## 宪章检查

*门禁：阶段 0 研究前通过；阶段 1 设计后复核通过。*

| 原则 | 检查 | 结论 |
|------|------|------|
| I. 独立库优先 | 白名单规则/匹配在 `domain-egress-policy` 中作为独立模块实现并单测 | 通过 |
| II. 面向接口开发 | 匹配通过 trait/纯函数边界暴露；gateway-entry 仅依赖策略 API | 通过 |
| III. 测试驱动开发（不可协商） | 先写 allowlist 与 gateway 集成测试 | 通过（实施阶段执行） |
| IV. 回归测试保障 | 新增命中/未命中/空白名单/并发回归 | 通过（实施阶段执行） |
| 技术与安全约束 | Fail Closed；不泄露凭据 | 通过 |

**门禁结果（设计前）**：通过，无违反项。

## 项目结构

### 文档（本功能）

```text
specs/010-egress-allowlist/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── egress-allowlist-contract.md
└── tasks.md
```

### 源代码（仓库根目录）

```text
crates/domain-egress-policy/
├── src/
│   ├── allowlist.rs                    # 新增：白名单模型/校验/匹配
│   ├── lib.rs                          # 导出
│   └── ...
└── tests/
    └── allowlist.rs                    # 新增单测

crates/gateway-entry/
├── src/
│   ├── model.rs                        # RoutedGatewayEntryConfig 增加 allowlist 字段
│   ├── validate.rs                     # 校验 allowlist
│   └── proxy.rs                        # 转发前 allowlist 判定
└── tests/
    └── allowlist.rs                    # 新增集成回归测试
```

**结构决策**：复用 `domain-egress-policy` 的域名规范化/匹配语义，避免重复逻辑；gateway-entry 仅做接入与错误映射。

## 复杂度追踪

无宪章违反项。
