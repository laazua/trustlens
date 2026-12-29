# 研究：候选出口选择适配器

- **Decision**：适配器放在 `gateway-entry`，新增对 rotation/load-balance 的依赖。
- **Rationale**：接线点在 gateway-entry；避免新 crate。
- **Decision**：选中项置前，其余保留原序。
- **Rationale**：兼容 failover 回退。
