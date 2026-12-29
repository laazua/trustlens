# 实施计划：出口故障切换

**分支**：`013-egress-failover` | **日期**：2026-12-29 | **规格**：`/specs/013-egress-failover/spec.md`  
**输入**：来自 `/specs/013-egress-failover/spec.md` 的功能规格

## 摘要

实现 PRD EG-007 最小切片：在 `gateway-entry` 中基于健康状态与连接结果做请求级安全切换。为 `RoutedGatewayEntryConfig` 增加可选 failover 候选映射与可选 `HealthView`（健康视图）接口；转发时按“主出口 + 备选出口”构建有序候选，优先 `Healthy`，其次 `Unknown`，跳过 `Unhealthy`；连接失败时尝试下一个；候选耗尽则 Fail Closed（失败即关闭）返回错误，不直连。不绕过 allowlist/domain policy/kill switch。

## 技术背景

**语言 / 版本**：Rust（stable，edition 2024）  
**主要依赖**：现有 workspace crates（`gateway-entry`、`domain-egress-policy`；`egress-health` 仅作概念对齐，运行时不新增依赖）  
**存储**：N/A（使用现有内存配置）  
**测试**：`cargo test -p gateway-entry`、`cargo test`  
**目标平台**：Linux  
**项目类型**：Rust workspace library（修改现有 crate）  
**性能目标**：请求级顺序尝试，候选数量小（配置级）  
**约束**：Fail Closed；不直连；不泄露敏感信息；不绕过既有安全判定；TDD  
**规模 / 范围**：`gateway-entry` 配置/代理逻辑 + 测试；同步 `app-isolation` 构造字段

## 宪章检查

| 原则 | 检查 | 结论 |
|------|------|------|
| I. 独立库优先 | 复用现有独立库；变更限制在 gateway-entry 最小切片 | 通过 |
| II. 面向接口开发 | `HealthView` trait 抽象健康状态来源 | 通过 |
| III. 测试驱动开发（不可协商） | 先写失败测试再实现 | 通过（实施阶段执行） |
| IV. 回归测试保障 | 切换成功/全失败阻断/unknown/不绕过安全判定回归 | 通过（实施阶段执行） |
| 技术与安全约束 | Fail Closed、无直连、无敏感信息泄露 | 通过 |

**门禁结果（设计前）**：通过。

## 项目结构

### 文档（本功能）

```text
specs/013-egress-failover/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── egress-failover-contract.md
└── tasks.md
```

### 源代码

```text
crates/gateway-entry/src/
├── model.rs      # 增加 HealthView/EgressHealthState/FailoverConfig 字段
├── proxy.rs      # 候选选择与连接失败切换
├── entry.rs      # 注入 health view
└── lib.rs        # 导出

crates/gateway-entry/tests/
└── failover.rs   # 新增回归测试

crates/app-isolation/src/    # 同步 RoutedGatewayEntryConfig 新字段（编译兼容）
```

## 复杂度追踪

无宪章违反项。
