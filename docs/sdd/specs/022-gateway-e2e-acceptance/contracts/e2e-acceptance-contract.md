# 契约：网关真实代理链路端到端验收

- **C-001**：`scripts/e2e-gateway-acceptance.sh` 默认执行本地 e2e 回归测试。
- **C-002**：e2e 回归测试覆盖 HTTP 代理成功与 CONNECT 成功。
- **C-003**：e2e 回归测试覆盖拒绝/Fail Closed 路径。
- **C-004**：失败时脚本/测试返回非零失败信号。
