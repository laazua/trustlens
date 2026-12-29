# 数据模型：应用流量隔离

## 实体：ApplicationIsolationChannelConfig（应用隔离通道配置）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `channel_id` | String，非空、唯一、trim 后不可为空 | 应用隔离通道标识 |
| `listen_addr` | String，非空、通道间唯一 | 该通道独立监听地址 |
| `policy` | `DomainEgressPolicy` | 通道内 Domain 路由策略 |
| `egresses` | `Vec<EgressBinding>`，非空 | 通道可用出口绑定集合 |
| `max_connections` | usize，> 0 | 通道并发连接上限 |
| `enabled` | bool | 通道是否启用 |

**校验规则**：
- `channel_id` 不能为空/空白/重复。
- `listen_addr` 不能为空/空白/重复。
- `egresses` 不能为空；每个 egress 通过既有绑定校验。
- `policy` 引用的 egress 必须存在于 `egresses`（复用既有路由配置校验）。

## 实体：AppIsolationConfig（应用隔离总配置）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `channels` | `Vec<ApplicationIsolationChannelConfig>`，非空 | 全部应用隔离通道 |

**校验规则**：
- 至少包含 1 个通道。
- 所有通道通过 `ApplicationIsolationChannelConfig` 校验。
- 通道集合内 `channel_id`、`listen_addr` 全局唯一。

## 实体：RequestChannelContext（请求通道上下文）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `channel_id` | String | 请求所属通道 |
| `listen_addr` | String | 实际接入监听地址 |
| `egress_binding_id` | String（转发时确定） | 实际选中的出口绑定 |

**规则**：
- 上下文由接入监听通道确定，不做猜测。
- 转发决策与 connector 查找仅在所属通道范围内执行。

## 实体：ChannelRuntimeState（通道运行状态）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `channel_id` | String | 通道标识 |
| `state` | `starting/running/stopped/failed` | 运行状态 |
| `listen_addr` | String | 实际监听地址 |
| `last_error` | Option<String> | 失败原因（不含凭据） |

## 状态转换

```text
配置校验通过
  -> 通道启动（starting）
  -> 监听成功（running）
  -> 请求按所属通道独立转发
  -> 出口/连接失败：返回明确错误（Fail Closed，不跨通道）
  -> 停止（stopped）
```
