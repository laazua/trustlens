# 研究：网关地理策略与节点注册表接线

- **Decision**：gateway-entry 直接依赖 egress-geo-policy 复用匹配逻辑。
- **Rationale**：避免重复规则。
- **Decision**：NodeRecord 增加 `country_code: Option<String>`、`region: Option<String>`。
- **Rationale**：统一注册表承载；可选不破坏语义。
- **Decision**：过滤顺序 build_candidates -> geo filter -> candidate_selector。
- **Rationale**：geo 是硬约束，selector 是排序。
