# 数据模型：网关候选出口选择接线

## 实体：CandidateSelector（候选选择器）

| 方法 | 说明 |
|------|------|
| `select(&self, primary: &str, candidates: &[String])` | 返回有序候选列表；空表示 Fail Closed |

## 实体：RoutedGatewayEntryConfig（扩展字段）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `candidate_selector` | Option<Arc<dyn CandidateSelector>>，默认 None | 可选候选选择策略 |
