# 研究：按 Domain 绑定出口策略

## 决策 1：独立策略库，不接入数据面

- **Decision**：新增 `crates/domain-egress-policy`，只提供模型/校验/解析；不修改 `gateway-entry` 数据面。
- **Rationale**：符合宪章 I（独立库）与最小切片；先把策略语义做正确、可测，再做接线。
- **Alternatives considered**：
  - 直接在 `gateway-entry` 中加路由：耦合网络数据面，范围过大。
  - 与 egress-binding 合并：职责混杂（绑定定义 vs 策略解析）。

## 决策 2：匹配模式仅支持精确与简单后缀通配

- **Decision**：支持 `example.com`（精确）与 `*.example.com`（后缀通配）；不支持正则。
- **Rationale**：覆盖 PRD 场景且可预测；正则会引入性能/歧义/安全风险。
- **Alternatives considered**：
  - 正则：表达力强但不可控。
  - 仅精确：无法覆盖子域场景。

## 决策 3：确定性优先级

- **Decision**：精确匹配 > 最具体后缀匹配（匹配域名段更多者优先）> 显式默认出口 > 无命中 Fail Closed。
- **Rationale**：满足 FR-003/FR-004；避免多规则命中不确定。
- **Alternatives considered**：
  - 按配置顺序：易误配且难审计。
  - 最长字符串：与域名语义不完全一致。

## 决策 4：Domain 规范化

- **Decision**：比较前做规范化：trim、ASCII 小写化、去除单个末尾 `.`；拒绝空值、含空白、含 `://`、含 `/`、含端口分隔的非法输入。
- **Rationale**：满足大小写无关与边界情况；避免把 URL 误当 Domain。
- **Alternatives considered**：
  - 原样字符串比较：会漏匹配大小写/末尾点。
  - 自动从 URL 提取 host：超出本期输入契约，易隐藏错误。

## 决策 5：冲突处理

- **Decision**：同一规范化模式重复出现（无论目标相同或不同）视为配置错误并拒绝。
- **Rationale**：避免歧义和“看似生效实际被覆盖”的隐患。
- **Alternatives considered**：
  - 后者覆盖前者：不透明。
  - 同目标去重：掩盖配置噪音。

## 决策 6：解析结果可解释

- **Decision**：成功结果包含 `egress_binding_id`、命中规则 id（或 default 标识）与匹配类型；失败结果区分“无命中/拒绝”与“配置非法”。
- **Rationale**：满足 FR-007/SC-005 与 Fail Closed。
- **Alternatives considered**：
  - 只返回出口 id：无法审计排查。
