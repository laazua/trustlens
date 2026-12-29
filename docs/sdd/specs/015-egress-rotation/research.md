# 研究：出口轮换

## 决策 1：独立 crate

- **Decision**：新增 `crates/egress-rotation`。
- **Rationale**：职责单一，可与 failover/selector 组合。
- **Alternatives considered**：塞入 gateway-entry：耦合增加。

## 决策 2：默认策略

- **Decision**：`RoundRobinRotation` 使用原子计数器循环选择。
- **Rationale**：确定性、无锁、满足最小范围。
- **Alternatives considered**：随机：不可预测；按时间：超范围。

## 决策 3：失败语义

- **Decision**：空候选池返回错误（Fail Closed）。
- **Rationale**：安全底线。
