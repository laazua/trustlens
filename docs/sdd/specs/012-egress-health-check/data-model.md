# 数据模型：出口健康检查

## 实体：EgressHealthStatus（出口健康状态）

| 值 | 说明 |
|----|------|
| `healthy` | 探测成功 |
| `unhealthy` | 探测失败/超时 |
| `unknown` | 尚未检查 |

## 实体：EgressHealthCheckResult（出口健康检查结果）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `egress_id` | String，非空 | 出口标识 |
| `status` | EgressHealthStatus | 检查结果 |
| `latency_ms` | Option<u64> | 检查耗时 |
| `reason` | Option<String> | 失败原因摘要（不含敏感信息） |
| `checked_at_ms` | u64 | 检查时间 |

## 实体：EgressHealthProbe（出口健康探测器）

| 方法 | 说明 |
|------|------|
| `probe(egress_id)` | 返回成功或失败原因（非敏感） |

## 实体：HealthCheckStore（健康状态存储）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `last_results` | Map<egress_id, EgressHealthCheckResult> | 最近一次结果 |
