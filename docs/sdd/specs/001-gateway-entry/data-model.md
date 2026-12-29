# 数据模型：正式网关入口

**日期**：2026-12-28  
**来源**：`spec.md` + `research.md`

## 实体

### 1. GatewayEntryConfig（网关入口配置）

| 字段 | 类型（逻辑） | 必填 | 说明 |
|------|--------------|------|------|
| `listen_addr` | Socket 地址字符串 | 是 | 本地监听地址，如 `127.0.0.1:8080` |
| `egress` | EgressBinding | 是 | 绑定的出口 |
| `max_connections` | 正整数 | 否 | 最大并发连接，默认 128 |

**校验规则**：
- `listen_addr` 必须可解析为合法 socket 地址；为空或格式非法时拒绝启动（FR-006）。
- `egress` 必须通过出口配置校验。
- `max_connections` 必须 > 0。

### 2. EgressBinding（出口绑定）

| 字段 | 类型（逻辑） | 必填 | 说明 |
|------|--------------|------|------|
| `id` | 字符串 | 是 | 出口标识（用于状态与错误归因） |
| `kind` | 枚举 | 是 | 本期为 `HttpProxy` |
| `endpoint` | URL 字符串 | 是 | 出口地址，如 `http://127.0.0.1:8081` |

**校验规则**：
- `id` 非空。
- `kind=HttpProxy` 时，`endpoint` 必须是 http URL，含 host 与显式端口，不含嵌入凭据（FR-002, FR-011）。

### 3. GatewayEntryStatus（入口运行状态）

| 字段 | 类型（逻辑） | 必填 | 说明 |
|------|--------------|------|------|
| `state` | 枚举 | 是 | `Starting` / `Running` / `Stopped` / `Failed` |
| `listen_addr` | Socket 地址字符串 | 是 | 实际监听地址 |
| `egress_id` | 字符串 | 是 | 绑定出口标识 |
| `last_error` | 字符串（可选） | 否 | 最近失败原因（不含敏感信息） |

**状态迁移**：

```text
[Created] -> Starting -> Running -> Stopped
                \-> Failed
Running -> Failed（运行时致命错误，不影响已定义的 Fail Closed 行为）
```

### 4. InboundConnection（入口连接）

| 字段 | 类型（逻辑） | 必填 | 说明 |
|------|--------------|------|------|
| `peer` | 客户端地址（可选） | 否 | 仅用于本地排障；默认不持久化 |
| `target` | 字符串 | 是 | 客户端请求的目标（host:port 或 URL） |

**约束**：每个连接独立处理；不得共享可变请求上下文（FR-010）。

### 5. ForwardingResult / ForwardingError（转发结果）

| 变体 | 含义 | 关键字段 |
|------|------|----------|
| `Success` | 转发成功 | 响应状态/隧道建立成功 |
| `EntryError` | 入口侧错误（协议/配置/监听） | `reason` |
| `EgressError` | 出口不可用或出口拒绝（Fail Closed） | `egress_id`, `reason` |
| `TargetError` | 经出口后目标不可达 | `target`, `reason` |

**校验规则**：
- 出口失败必须归为 `EgressError`，不得触发直连（FR-008, FR-009）。
- 错误信息不得包含请求正文、凭据、本地账号标识（FR-011）。

## 与需求映射

| 实体/规则 | 覆盖需求 |
|-----------|----------|
| GatewayEntryConfig.listen_addr | FR-001, FR-006 |
| EgressBinding | FR-002, FR-003 |
| GatewayEntryStatus | FR-005, FR-006, FR-007 |
| ForwardingError 归因 + Fail Closed | FR-008, FR-009 |
| InboundConnection 独立上下文 | FR-010 |
| 全模型数据最小化 | FR-011 |
