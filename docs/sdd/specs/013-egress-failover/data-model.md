# 数据模型：出口故障切换

## 实体：EgressHealthState（出口健康状态视图）

| 值 | 说明 |
|----|------|
| `Healthy` | 可优先使用 |
| `Unhealthy` | 跳过 |
| `Unknown` | 无 Healthy 时可尝试 |

## 实体：HealthView（健康状态视图接口）

| 方法 | 说明 |
|------|------|
| `health_status(egress_id)` | 返回 `EgressHealthState` |

## 实体：FailoverConfig（故障切换配置）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `candidates_by_primary` | Map<String, Vec<String>> | 主出口到有序备选出口列表；缺失表示无备选 |
| `try_unknown` | bool，默认 true | 无 Healthy 时是否尝试 Unknown |

## 实体：EgressSelection（出口选择结果，内部观测）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `selected_egress_id` | Option<String> | 最终成功出口 |
| `failover_used` | bool | 是否发生切换 |
| `reason` | String | 非敏感摘要 |
