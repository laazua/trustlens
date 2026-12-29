# 数据模型：会话隔离

## 实体：SessionContext（会话上下文）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `session_scope` | 连接会话（每 accept 一份） | 会话边界单位 |
| `client_stream` | 独占连接 | 客户端侧连接，不与其他会话共享 |
| `upstream_tunnel` | 独占连接（建立后） | 上游连接，不跨会话复用 |
| `request_buffer` | 会话局部缓冲 | 请求头/体读取缓冲，仅当前会话可见 |
| `route_result` | 会话局部结果 | 目标/出口选择结果，仅当前会话可见 |

**规则**：
- 每个会话拥有独立 `client_stream`、`request_buffer`、`route_result`、`upstream_tunnel`。
- 禁止跨会话共享上述字段对应的运行时状态。

## 实体：SessionLifecycleState（会话生命周期状态）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `state` | `accepted/active/closed/failed` | 会话生命周期 |
| `error` | Option<String> | 失败原因（不含凭据） |

**状态转换**：

```text
accepted -> active -> closed
accepted/active -> failed
```

## 实体：SessionAdmission（会话准入）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `max_concurrent_sessions` | usize，> 0 | 并发会话上限 |
| `admitted` | bool | 是否获得独立会话上下文 |

**规则**：
- `admitted=false` 时必须 Fail Closed（明确拒绝），不得复用已有会话上下文。
