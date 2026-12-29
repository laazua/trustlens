# 契约：出口健康检查

## 契约要求

- **C-001**：`probe` 成功 => `healthy`；失败/超时 => `unhealthy`。
- **C-002**：结果包含 `egress_id`、`status`、`checked_at_ms`；失败时包含非敏感 `reason`。
- **C-003**：`reason` 不得包含凭据/密码/authorization 原始值。
- **C-004**：可按 `egress_id` 查询最近结果；未检查返回 `unknown`。
- **C-005**：单个出口失败不影响其他出口检查。

## 验证契约

- 健康/不健康/超时分类正确。
- 多出口互不影响。
- 未知查询返回 unknown。
