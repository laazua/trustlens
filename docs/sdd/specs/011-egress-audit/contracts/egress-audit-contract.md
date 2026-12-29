# 契约：出口审计

## 目标

定义出口策略执行结果的审计记录契约。

## 契约要求

- **C-001（结果分类）**：`AuditOutcome` 仅允许 `allowed`/`denied`/`failed`。
- **C-002（必要字段）**：记录包含 `ts_ms`、`domain`、`outcome`、`reason`；有出口时包含 `egress_id`。
- **C-003（脱敏）**：`reason`/记录不得包含凭据、请求体、敏感请求头原始值。
- **C-004（有界）**：`AuditStore.capacity>0`；超限淘汰最旧记录。
- **C-005（可查询）**：可读取最近记录快照。
- **C-006（不影响主路径）**：审计记录失败/异常不得改变放行/拒绝/失败的原判定。

## 验证契约

- 放行/拒绝/失败各产生正确 outcome 记录。
- 记录不含 `password`/`authorization`/cookie 原始值。
- 超限后保留最近 N 条。
