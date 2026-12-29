# 契约：地理位置策略

- **C-001**：满足 `GeoRule` 的节点 MUST 被返回。
- **C-002**：无匹配 MUST Fail Closed。
- **C-003**：非法 `GeoRule.country_code` / `GeoNode.country_code` MUST 被拒绝。
- **C-004**：`GeoSelector` MUST 可替换。
