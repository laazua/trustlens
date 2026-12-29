# 研究：网关入口按 Domain 路由出口

## 决策 1：在 `gateway-entry` 内扩展，不新建 crate

- **Decision**：修改现有 `crates/gateway-entry`，新增路由配置与请求路径解析。
- **Rationale**：请求路径本就属于 gateway-entry；新建 crate 只会增加转发胶水。
- **Alternatives considered**：
  - 新建 `gateway-routing` crate：多一层组装，当前无复用收益。

## 决策 2：配置模型改为“策略 + 出口绑定集合”

- **Decision**：`RoutedGatewayEntryConfig` 包含 `listen_addr`、`policy: DomainEgressPolicy`、`egresses: Vec<EgressBinding>`、`max_connections`。
- **Rationale**：满足 FR-001/FR-002/FR-004；显式提供可用绑定集合，便于校验引用完整性。
- **Alternatives considered**：
  - 保留单 egress 字段：无法表达 Domain 路由。
  - 运行时动态发现：超出范围且不利于 Fail Closed。

## 决策 3：Connector 注册表按 id 查找

- **Decision**：`GatewayEntry::new` 接收 `HashMap<String, C>`（key=egress id，value=connector）；请求按解析出的 egress id 查找。
- **Rationale**：保持 `EgressConnector` trait 不变；测试可注入不同 FakeEgress；实现最小。
- **Alternatives considered**：
  - 修改 `EgressConnector::connect` 增加 egress_id 参数：影响现有 trait/实现面更大。
  - 动态 trait object 注册表：需要 async trait/boxing 改动，不必要。

## 决策 4：Domain 提取规则

- **Decision**：CONNECT 从 authority（`host:port`）提取 host；HTTP 代理从绝对 URI 提取 host；提取后交给 `domain-egress-policy` 规范化/校验。无法提取或非法时 Fail Closed（返回 400/拒绝）。
- **Rationale**：覆盖现有两种请求形态（FR-005/FR-006）；避免在入口重复实现域名规则。
- **Alternatives considered**：
  - 入口自行完整规范化：重复 004 逻辑。
  - 放宽非法输入：违反 Fail Closed。

## 决策 5：绑定不可用的判定点

- **Decision**：启动/构造时校验“策略引用的 id 必须存在于 egresses 且绑定启用”；请求时若 id 未找到（防御）或 connector 建立连接失败则 Fail Closed 拒绝该请求。
- **Rationale**：尽早暴露配置错误（FR-004/SC-003），同时覆盖运行时不可用。
- **Alternatives considered**：
  - 仅请求时发现：配置错误暴露过晚。
  - 仅启动时检查：无法覆盖运行时连接失败。

## 决策 6：错误响应

- **Decision**：策略未命中/Domain 非法/绑定缺失 -> `403 Forbidden`（或 400 对非法请求）+ 简短错误体；出口连接失败保持现有 `502 Bad Gateway` 语义。均不回退直连。
- **Rationale**：区分客户端/策略拒绝与上游失败；保持现有 egress 失败语义不回归。
- **Alternatives considered**：
  - 全部返回 502：掩盖策略拒绝性质。
  - 静默断开：不利于排查。
