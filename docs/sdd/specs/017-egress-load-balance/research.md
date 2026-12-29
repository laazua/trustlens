# 研究：出口负载均衡

## 决策 1：独立 crate
- **Decision**：新增 `crates/egress-load-balance`。
- **Rationale**：职责清晰，可与 rotation/failover 组合。
- **Alternatives considered**：复用 egress-rotation：语义混杂。

## 决策 2：默认策略
- **Decision**：`RoundRobinBalancer` 原子计数循环分配。
- **Rationale**：确定性、最小实现。

## 决策 3：失败语义
- **Decision**：空池 Fail Closed。
