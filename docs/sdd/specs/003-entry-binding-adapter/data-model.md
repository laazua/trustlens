# 数据模型：入口与出口绑定模型集成

## 实体：EgressBinding（出口绑定，权威模型）

来源：`crates/egress-binding/src/model.rs`（权威）

| 字段 | 约束 | 说明 |
|------|------|------|
| `id` | 非空、trim 后非空、配置内唯一 | 出口标识 |
| `kind` | `EgressKind::HttpProxy`（本期） | 出口类型 |
| `endpoint` | 非空、`http`、含 host、显式端口、无嵌入凭据 | 出口端点 |
| `enabled` | bool | 是否可用；`false` 在入口接入时必须被拒绝 |

## 实体：GatewayEntryConfig（网关入口配置）

来源：`crates/gateway-entry/src/model.rs`（入口侧配置面）

| 字段 | 约束 | 说明 |
|------|------|------|
| `listen_addr` | 非空、合法 socket 地址 | 入口监听地址 |
| `egress` | 必须通过统一绑定校验，且 `enabled=true` | 绑定出口 |
| `max_connections` | > 0 | 连接上限 |

## 实体：BindingAdapter（绑定适配）

逻辑实体（转换/构造行为）：

| 输入 | 输出 | 规则 |
|------|------|------|
| `egress_binding::EgressBinding` | `gateway_entry::EgressBinding`（或等价配置） | 字段一一映射；`kind` 映射到入口侧同名枚举 |
| `egress_binding::BindingConfigError` | `gateway_entry::EntryError::InvalidConfig` | 字段名映射为 `egress.id` / `egress.endpoint`；不回显凭据 |

## 状态与规则

```text
egress-binding::EgressBinding
  -> 适配/校验（权威规则）
     -> 合法且 enabled=true：可构造 GatewayEntryConfig
     -> 非法：EntryError::InvalidConfig（字段可定位）
     -> enabled=false：EntryError::InvalidConfig/明确拒绝（Fail Closed）
```

## 关系

- `GatewayEntryConfig` 1 --- 1 入口侧 `EgressBinding`。
- 入口侧 `EgressBinding` 语义由 `egress-binding::EgressBinding` 权威定义；入口侧仅保留兼容壳与字段名映射。
