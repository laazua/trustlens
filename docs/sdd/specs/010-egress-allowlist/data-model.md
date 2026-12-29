# 数据模型：出口白名单

## 实体：TargetAllowlist（出口白名单）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `rules` | Vec<AllowlistRule>；启用时可为空 | 允许目标规则集合；空集合表示拒绝所有目标 |

**规则**：
- 白名单启用且 `rules` 为空时，所有目标必须被拒绝（Fail Closed）。
- 规则按域名规范化后判重。

## 实体：AllowlistRule（白名单规则）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `pattern` | String，非空，合法域名或 `*.example.com` | 目标匹配规则 |

## 实体：AllowlistDecision（白名单判定结果）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `allowed` | bool | 是否允许 |
| `matched_pattern` | Option<String> | 命中规则（规范化后） |
| `reason` | String | 可定位原因（不含敏感信息） |

## 配置接入

| 实体.字段 | 类型/约束 | 说明 |
|-----------|-----------|------|
| `RoutedGatewayEntryConfig.allowlist` | Option<TargetAllowlist>；`None`=未启用 | 未配置时保持现有行为；`Some` 时启用白名单判定 |
