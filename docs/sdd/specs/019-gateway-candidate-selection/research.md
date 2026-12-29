# 研究：网关候选出口选择接线

## 决策 1：trait 放在 gateway-entry
- **Decision**：在 `gateway-entry` 定义 `CandidateSelector` trait。
- **Rationale**：避免 crate 间循环依赖；rotation/load-balance 可通过适配器实现。

## 决策 2：注入点
- **Decision**：`RoutedGatewayEntryConfig.candidate_selector: Option<Arc<dyn CandidateSelector>>`。
- **Rationale**：向后兼容，默认 None。

## 决策 3：失败语义
- **Decision**：选择器返回空列表 => Fail Closed（不连接）。
