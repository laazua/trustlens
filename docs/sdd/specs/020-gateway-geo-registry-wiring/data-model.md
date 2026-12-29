# 数据模型：网关地理策略与节点注册表接线

## 实体：NodeRecord（扩展字段）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `country_code` | Option<String> | 可选国家代码 |
| `region` | Option<String> | 可选区域 |

## 实体：GeoFilterConfig（地理过滤配置）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `rule` | egress_geo_policy::GeoRule | 地理规则（含 `GeoRule.country_code`、`GeoRule.region`） |
| `nodes` | Vec<egress_geo_policy::GeoNode> | 节点地理元数据（含 `GeoNode.id`、`GeoNode.country_code`、`GeoNode.region`） |

## 实体：RoutedGatewayEntryConfig（扩展字段）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `geo_filter` | Option<GeoFilterConfig>，默认 None | 可选地理过滤 |
