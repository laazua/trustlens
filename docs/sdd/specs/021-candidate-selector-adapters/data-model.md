# 数据模型：候选出口选择适配器

## 实体：RotationCandidateSelector（轮换候选选择适配器）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `policy` | Arc<dyn egress_rotation::RotationPolicy> | 底层轮换策略 |

## 实体：LoadBalanceCandidateSelector（负载均衡候选选择适配器）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `balancer` | Arc<dyn egress_load_balance::LoadBalancer> | 底层负载均衡器 |
