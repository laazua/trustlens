# 数据模型：地理位置策略

## 实体：GeoNode（地理节点）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `id` | String，非空 | 节点标识 |
| `country_code` | String，非空，两字母 | 国家代码（规范化后比较） |
| `region` | Option<String> | 可选区域 |

## 实体：GeoRule（地理规则）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `country_code` | String，非空，两字母 | 目标国家代码 |
| `region` | Option<String> | 可选区域约束 |

## 实体：GeoSelection（地理选择结果）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `matched_node_ids` | Vec<String>，非空（成功时） | 匹配节点标识（有序） |

## 实体：GeoSelector（地理选择器）

| 方法 | 说明 |
|------|------|
| `select(&self, nodes: &[GeoNode], rule: &GeoRule)` | 返回 `GeoSelection` 或 Fail Closed 错误 |
