# 契约：gateway-entry Domain 路由

## 目标

定义网关入口按 Domain 选择出口绑定的配置、校验与请求处理契约。

## 公共 API（契约级）

```rust
pub struct RoutedGatewayEntryConfig {
    pub listen_addr: String,
    pub policy: domain_egress_policy::DomainEgressPolicy,
    pub egresses: Vec<EgressBinding>,
    pub max_connections: usize,
}

pub struct GatewayEntry<C: EgressConnector + 'static> { /* ... */ }

impl<C: EgressConnector + 'static> GatewayEntry<C> {
    pub fn new(
        config: RoutedGatewayEntryConfig,
        connectors: std::collections::HashMap<String, C>,
    ) -> Result<Self, EntryError>;

    pub async fn start(&mut self) -> Result<(), EntryError>;
    pub fn status(&self) -> GatewayEntryStatus;
    pub async fn stop(&mut self) -> Result<(), EntryError>;
}
```

（允许补充 builder/便捷构造，但不得破坏上述语义。）

## 契约要求

- **C-001（策略驱动）**：每个请求 MUST 先提取目标 Domain，再用 `DomainPolicyResolver::resolve` 选择出口。
- **C-002（命中转发）**：命中出口且 connector 可用时，请求通过该 connector 转发。
- **C-003（Fail Closed：未命中/非法 Domain）**：策略返回 `NoMatch`/`InvalidDomain`/`InvalidPolicy` 时拒绝请求，不直连、不回退。
- **C-004（Fail Closed：绑定不可用）**：命中出口 id 不存在于注册表/配置，或 connector 连接失败时拒绝请求，不回退其他出口。
- **C-005（形态兼容）**：CONNECT 与普通 HTTP 代理请求均适用 C-001~C-004。
- **C-006（配置校验）**：构造/启动前校验 listen_addr、max_connections、egress 绑定合法性与唯一性、policy 合法性、策略引用 id 完整性、connector 覆盖性。
- **C-007（生命周期不回归）**：start/stop/status 语义与并发限制保持有效。
- **C-008（接口边界）**：策略解析通过 `DomainPolicyResolver` trait；连接通过 `EgressConnector` trait。

## 错误契约

- 配置错误：`EntryError::InvalidConfig { field, reason }`（字段可定位）。
- 请求阶段策略拒绝：返回 HTTP 错误响应（建议 403；非法请求 400），不建立上游隧道。
- 出口连接失败：保持 `502 Bad Gateway`，不回退。

## 测试契约

- 两个 Domain 命中不同出口 -> 各走各的 connector。
- 未命中 Domain -> 请求被拒绝，无上游连接。
- 命中但 connector 缺失/失败 -> 请求被拒绝/502（按失败类型），无回退。
- CONNECT/HTTP 两种形态均覆盖。
- 既有生命周期/并发测试在新配置模型下通过。
