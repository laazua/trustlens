# 契约：出口 IP 管理

## 契约要求

- **C-001**：合法 `NodeRecord` 登记后可按 `NodeRecord.id` 查询到一致信息。
- **C-002**：非法 `NodeRecord.egress_ip`/空字段 MUST 被拒绝（Fail Closed）。
- **C-003**：重复 `NodeRecord.id` MUST 被拒绝，不覆盖。
- **C-004**：`set_status` 更新后 `NodeRecord.status` 可查询到最新值。
- **C-005**：查询不存在 id MUST 返回明确错误。

## 验证契约

- 登记+查询一致。
- 非法 IP/空字段拒绝。
- 重复 id 拒绝。
- 状态更新生效。
- 不存在 id 报错。
