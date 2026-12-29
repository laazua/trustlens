# 研究：出口选择策略

## 决策 1：落点

- **Decision**：在 `domain-egress-policy` crate 扩展选择接口。
- **Rationale**：该 crate 已拥有规则匹配与 Fail Closed 语义，改动最小。
- **Alternatives considered**：新 crate：增加依赖与重复模型。

## 决策 2：接口形态

- **Decision**：定义 `EgressSelector` trait，输入 `SelectionRequest`，输出 `SelectionResult`（有序候选）。
- **Rationale**：满足 FR-005，后续可替换为成本/探测驱动实现。
- **Alternatives considered**：只加函数不加 trait：无法替换。

## 决策 3：兼容性

- **Decision**：保留现有 `resolve()`；新 `select()` 基于同一匹配逻辑返回候选列表（当前单候选）。
- **Rationale**：不破坏已有调用方。
- **Alternatives considered**：重写 resolve 签名：破坏兼容。

## 决策 4：失败语义

- **Decision**：无匹配/空候选返回错误（Fail Closed）。
- **Rationale**：满足 FR-004/SC-002。
