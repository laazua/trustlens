# 研究：出口健康检查

## 决策 1：独立 crate

- **Decision**：新增 `crates/egress-health` 独立库。
- **Rationale**：EG-007 故障切换可直接复用；符合宪章独立库优先。
- **Alternatives considered**：放入 gateway-entry：耦合过强。

## 决策 2：探测抽象

- **Decision**：定义 `EgressHealthProbe` trait，返回健康/失败；checker 负责计时与状态存储。
- **Rationale**：可测、可替换真实探测。
- **Alternatives considered**：直接 TCP 探测硬编码：不可测。

## 决策 3：状态模型

- **Decision**：`healthy/unhealthy/unknown` 三态；结果含 `latency_ms`/`reason`/`checked_at_ms`。
- **Rationale**：满足 FR-002/FR-003，简单明确。
- **Alternatives considered**：复杂评分模型：超出最小范围。

## 决策 4：失败语义

- **Decision**：探测错误/超时均记为 `unhealthy`，reason 不含凭据。
- **Rationale**：Fail Closed，安全。
