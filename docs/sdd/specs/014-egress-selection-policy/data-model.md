# 数据模型：出口选择策略

## 实体：SelectionRequest（选择请求）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `domain` | String，非空 | 目标域名 |

## 实体：SelectionResult（选择结果）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `candidates` | Vec<String>，非空有序 | 候选出口标识列表 |
| `matched_rule_id` | Option<String> | 命中规则 |
| `match_kind` | MatchKind | 匹配类型 |

## 实体：EgressSelector（出口选择器）

| 方法 | 说明 |
|------|------|
| `select(&self, req: &SelectionRequest)` | 返回 `SelectionResult` 或 Fail Closed 错误 |
