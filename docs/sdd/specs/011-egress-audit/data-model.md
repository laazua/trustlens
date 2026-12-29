# 数据模型：出口审计

## 实体：EgressAuditRecord（出口审计记录）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `ts_ms` | u64 | 记录时间（毫秒） |
| `domain` | String | 目标域名（规范化后/原始可定位值） |
| `outcome` | AuditOutcome | `allowed`/`denied`/`failed` |
| `reason` | String，非敏感 | 原因摘要（不含凭据/敏感头/体） |
| `egress_id` | Option<String> | 命中出口标识（如有） |

## 实体：AuditOutcome（审计结果）

| 值 | 说明 |
|----|------|
| `allowed` | 策略允许并已建立转发 |
| `denied` | 策略/白名单拒绝 |
| `failed` | 执行失败（如隧道不可用） |

## 实体：AuditStore（审计存储）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `capacity` | usize，>0 | 最大记录数 |
| `records` | 有界队列 | 超限淘汰最旧记录 |

## 接口

- `AuditSink::record(&self, record: EgressAuditRecord)`：记录一条审计。
- `InMemoryAuditStore::snapshot(&self) -> Vec<EgressAuditRecord>`：读取当前记录副本。
