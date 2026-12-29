# 研究：出口白名单

## 决策 1：实现位置

- **Decision**：在 `crates/domain-egress-policy` 新增 allowlist 模型/校验/匹配，并在 `crates/gateway-entry` 转发前接入。
- **Rationale**：复用现有域名规范化与通配匹配语义；保持策略逻辑独立可测；gateway-entry 只做接入。
- **Alternatives considered**：
  - 新增独立 crate：更纯粹但增加 workspace 接线成本，本切片收益不大。
  - 仅在 gateway-entry 写匹配：会重复域名规则逻辑。

## 决策 2：向后兼容与默认语义

- **Decision**：`RoutedGatewayEntryConfig.allowlist` 为 `Option<TargetAllowlist>`。`None` 表示未启用白名单（保持现有行为）；`Some` 表示启用，空规则按 Fail Closed（失败即关闭）拒绝所有目标。
- **Rationale**：满足“空白名单拒绝”同时不破坏既有调用方。
- **Alternatives considered**：
  - 默认空列表即拒绝：会破坏现有配置/测试语义。

## 决策 3：匹配规则

- **Decision**：支持精确域名与 `*.example.com` 后缀通配；使用现有规范化（trim/小写/去末尾点）；不支持正则/CIDR/端口/路径。
- **Rationale**：与现有 domain policy 一致，最小可测。
- **Alternatives considered**：
  - URL/path/CIDR 规则：超出本期范围。

## 决策 4：拒绝行为

- **Decision**：白名单未命中时在转发前返回明确 403 错误，不建立上游连接，不泄露凭据。
- **Rationale**：满足 FR-003/FR-004/FR-007 与 Fail Closed。
- **Alternatives considered**：
  - 静默丢弃：不可定位。
