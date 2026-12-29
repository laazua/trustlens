# 数据模型：按 Domain 绑定出口策略

## 实体：DomainEgressRule（Domain 出口规则）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `id` | String，非空，trim 后非空，策略内唯一 | 规则标识，用于审计/排查 |
| `pattern` | String，非空，规范化后为合法 Domain 模式；仅允许精确域名或 `*.example.com` 后缀通配 | 匹配模式 |
| `egress_binding_id` | String，非空，trim 后非空 | 目标出口绑定 id（引用 egress-binding 语义） |

**校验规则**：
- `id` 为空/空白 -> 配置错误（字段 `rules[].id`）
- `pattern` 为空/非法/含 scheme/含路径/含端口/含空白 -> 配置错误（字段 `rules[].pattern`）
- `egress_binding_id` 为空/空白 -> 配置错误（字段 `rules[].egress_binding_id`）
- 规范化后 `pattern` 重复 -> 配置错误（冲突规则）

## 实体：DomainEgressPolicy（Domain 出口策略）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `rules` | `Vec<DomainEgressRule>` | 规则集合 |
| `default_egress_binding_id` | `Option<String>`；若存在则非空、trim 后非空 | 显式默认出口；无命中时使用 |

**校验规则**：
- `default_egress_binding_id` 为 Some 但空白 -> 配置错误（字段 `default_egress_binding_id`）
- 规则冲突（重复规范化 pattern）-> 配置错误

## 实体：EgressResolution（出口解析结果）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `egress_binding_id` | String | 选中的出口绑定 id |
| `matched_rule_id` | Option<String> | 命中规则 id；默认命中时为 None |
| `match_kind` | `MatchKind` | `Exact` / `SuffixWildcard` / `Default` |
| `matched_pattern` | Option<String> | 命中的规范化模式；默认时为 None |

## 辅助类型

- `MatchKind`：`Exact` | `SuffixWildcard` | `Default`
- `DomainPolicyConfigError`：`InvalidField { field, reason }` / `DuplicatePattern { pattern }`
- `DomainResolutionError`：`NoMatch { domain }` / `InvalidDomain { domain, reason }` / `InvalidPolicy { source }`

## 解析规则

```text
输入 Domain
  -> 规范化（trim/lowercase/去末尾点）
  -> 非法则 InvalidDomain（Fail Closed）
  -> 精确规则命中 => Exact
  -> 否则最长后缀通配命中 => SuffixWildcard
  -> 否则 default_egress_binding_id 存在 => Default
  -> 否则 NoMatch（Fail Closed）
```

## 关系

- `DomainEgressPolicy` 1 --- * `DomainEgressRule`。
- `DomainEgressRule.egress_binding_id` 引用出口绑定 id（逻辑引用，不做网络存在性校验）。
