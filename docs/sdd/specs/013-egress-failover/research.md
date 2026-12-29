# 研究：出口故障切换

## 决策 1：切换位置

- **Decision**：在 `gateway-entry` 的 proxy 转发路径实现请求级切换。
- **Rationale**：该层已拥有 allowlist/policy/connector/audit 决策点，能保证不绕过安全判定。
- **Alternatives considered**：新独立运行时编排器：超出最小范围。

## 决策 2：健康状态抽象

- **Decision**：定义 `HealthView` trait + `EgressHealthState`（Healthy/Unhealthy/Unknown）。
- **Rationale**：面向接口，测试可注入 fake；不强绑 egress-health 具体类型。
- **Alternatives considered**：直接依赖 `egress-health::HealthChecker` 泛型：侵入 gateway-entry 类型。

## 决策 3：候选顺序

- **Decision**：候选 = 主出口 + 配置的 failover 列表；优先 Healthy，再 Unknown；跳过 Unhealthy。
- **Rationale**：满足 FR-002/FR-003，行为可预测。
- **Alternatives considered**：随机/负载均衡：超范围且不可预测。

## 决策 4：失败语义

- **Decision**：候选连接失败继续下一个；全部耗尽返回 502 Fail Closed；不直连。
- **Rationale**：满足 FR-004/SC-002。
- **Alternatives considered**：直连回退：违反安全约束。
