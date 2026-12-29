# 数据模型：网关入口按 Domain 路由出口

## 实体：RoutedGatewayEntryConfig（路由入口配置）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `listen_addr` | String，非空，合法 SocketAddr | 入口监听地址 |
| `policy` | `DomainEgressPolicy`，必须通过 `validate()` | Domain 出口策略（权威来源） |
| `egresses` | `Vec<EgressBinding>`，非空，id 唯一，元素启用且通过校验 | 可用出口绑定集合 |
| `max_connections` | usize，> 0 | 最大并发连接数 |

**校验规则**：
- `listen_addr` 非法 -> `InvalidConfig(field="listen_addr")`
- `max_connections == 0` -> `InvalidConfig(field="max_connections")`
- `egresses` 为空 -> `InvalidConfig(field="egresses")`
- egress id 重复/空/endpoint 非法 -> `InvalidConfig(field="egress.id"/"egress.endpoint")`（复用现有字段映射）
- egress `enabled=false` -> `InvalidConfig(field="egress.enabled")`
- `policy.validate()` 失败 -> `InvalidConfig(field="policy.*")`（映射策略错误字段）
- 策略引用的 `egress_binding_id`（含 default）在 egresses 中不存在 -> `InvalidConfig(field="policy.rules[].egress_binding_id"` 或 `field="policy.default_egress_binding_id")`

## 实体：EgressBindingRegistry（出口绑定注册表）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| connectors | `HashMap<String, Arc<C>>`，key 为 egress id | 按 id 查找 connector；C: EgressConnector |

**校验规则**：
- 每个 config.egresses.id 必须存在对应 connector；缺失 -> `InvalidConfig(field="egresses")`
- registry 中多余 id 不影响正确性（实现可忽略），但推荐一一对应。

## 实体：DomainRouteDecision（Domain 路由决策）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `domain` | String（规范化后） | 请求目标 Domain |
| `egress_id` | String | 选中的出口 id |
| `source` | `Exact`/`SuffixWildcard`/`Default` | 命中来源（来自策略解析） |

## 请求处理状态

```text
收到请求
  -> 提取目标 Domain（CONNECT authority host / HTTP absolute URI host）
     -> 提取失败：Fail Closed（400）
  -> policy.resolve(domain)
     -> NoMatch / InvalidDomain / InvalidPolicy：Fail Closed（403/400）
  -> registry 查找 egress_id
     -> 缺失：Fail Closed（403）
  -> connector.connect(target)
     -> 失败：502（不回退）
  -> 转发成功
```

## 关系

- `RoutedGatewayEntryConfig` 1 --- 1 `DomainEgressPolicy`。
- `RoutedGatewayEntryConfig` 1 --- * `EgressBinding`。
- `DomainEgressPolicy` 规则引用的 `egress_binding_id` 必须存在于 `RoutedGatewayEntryConfig.egresses`。
