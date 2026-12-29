# 数据模型：出口负载均衡

## 实体：BalancePool（候选池）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `candidates` | Vec<String>，可空但空时选择失败 | 候选节点标识 |

## 实体：BalanceDecision（分配决策）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `selected_id` | String，非空 | 选中节点标识 |
| `index` | usize | 选择索引 |

## 实体：LoadBalancer（负载均衡器）

| 方法 | 说明 |
|------|------|
| `select(&self, pool: &BalancePool)` | 返回 `BalanceDecision` 或 Fail Closed 错误 |
