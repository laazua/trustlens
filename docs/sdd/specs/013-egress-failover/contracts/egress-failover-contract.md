# 契约：出口故障切换

## 契约要求

- **C-001**：存在 Healthy 备选时，主出口不可用请求 MUST 通过备选成功。
- **C-002**：连接失败 MUST 触发下一候选尝试（按顺序）。
- **C-003**：无可用候选时 MUST Fail Closed（失败即关闭），不得直连。
- **C-004**：failover MUST 不绕过 allowlist/domain policy/kill switch。
- **C-005**：错误/原因摘要 MUST 不包含凭据或敏感配置。

## 验证契约

- 主不健康 + 备健康 => 走备选成功。
- 主连接失败 + 备成功 => 切换成功。
- 全失败 => 502/拒绝，无直连。
- allowlist 拒绝时不发生 failover 转发。
