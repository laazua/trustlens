# 研究：网关真实代理链路端到端验收

## 决策 1：回归测试不依赖外网
- **Decision**：e2e 回归测试使用本地 mock target + gateway-entry。
- **Rationale**：可重复、可在 CI 运行。
- **Alternatives considered**：依赖外网：不稳定。

## 决策 2：脚本分默认与可选真实链路
- **Decision**：脚本默认跑本地 e2e；设置 `RUN_REAL_PROXY_SMOKE=1` 且提供 `PROXY_URL` 时才跑真实外部 smoke。
- **Rationale**：兼顾本地确定性与真实链路验收。

## 决策 3：覆盖范围
- **Decision**：覆盖 HTTP 代理成功、CONNECT 成功、策略拒绝（Fail Closed）。
- **Rationale**：覆盖核心成功/失败路径。
