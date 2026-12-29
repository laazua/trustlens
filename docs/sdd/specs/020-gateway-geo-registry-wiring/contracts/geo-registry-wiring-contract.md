# 契约：网关地理策略与节点注册表接线

- **C-001**：配置 `GeoFilterConfig` 时仅地理匹配候选可被使用。
- **C-002**：无匹配 MUST Fail Closed。
- **C-003**：无 `GeoFilterConfig` 时行为不变。
- **C-004**：`NodeRecord.country_code`/`NodeRecord.region` 可选并可查询。
