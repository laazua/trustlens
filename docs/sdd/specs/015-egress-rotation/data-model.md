# 数据模型：出口轮换

## 实体：RotationPool（轮换池）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `candidates` | Vec<String>，可空但空时选择失败 | 有序候选出口标识 |

## 实体：RotationDecision（轮换决策）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `selected_id` | String，非空 | 选中的出口标识 |
| `index` | usize | 本次选择索引 |

## 实体：RotationPolicy（轮换策略）

| 方法 | 说明 |
|------|------|
| `select(&self, pool: &RotationPool)` | 返回 `RotationDecision` 或 Fail Closed 错误 |
