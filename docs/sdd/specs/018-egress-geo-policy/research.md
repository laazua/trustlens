# 研究：地理位置策略

## 决策 1：独立 crate
- **Decision**：新增 `crates/egress-geo-policy`。
- **Rationale**：与节点/IP 管理解耦，便于组合。

## 决策 2：国家代码规范化
- **Decision**：国家代码按两字母、大小写不敏感规范化为大写比较。
- **Rationale**：确定性、无外部依赖。
- **Alternatives considered**：引入国家代码库：超出最小范围。

## 决策 3：失败语义
- **Decision**：无匹配/非法规则返回错误（Fail Closed）。
