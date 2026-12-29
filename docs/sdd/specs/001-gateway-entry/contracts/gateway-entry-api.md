# 契约：gateway-entry 库 API

**类型**：Rust library 公共接口契约 + 本地网关入口行为契约  
**日期**：2026-12-28

## 公共接口（Rust）

```rust
pub trait EgressConnector: Send + Sync {
    fn connect(&self, target: &TargetAddr) -> Result<BoxedTunnel, ForwardingError>;
}

pub struct GatewayEntry<C: EgressConnector> {
    /* config + connector + runtime handle */
}

impl<C: EgressConnector> GatewayEntry<C> {
    pub fn new(config: GatewayEntryConfig, connector: C) -> Result<Self, EntryError>;
    pub async fn start(&mut self) -> Result<(), EntryError>;
    pub fn status(&self) -> GatewayEntryStatus;
    pub async fn stop(&mut self) -> Result<(), EntryError>;
}

pub struct GatewayEntryConfig {
    pub listen_addr: String,
    pub egress: EgressBinding,
    pub max_connections: usize,
}

pub struct EgressBinding {
    pub id: String,
    pub kind: EgressKind,      // HttpProxy
    pub endpoint: String,
}

pub enum EgressKind { HttpProxy }

pub struct GatewayEntryStatus {
    pub state: EntryState,     // Starting/Running/Stopped/Failed
    pub listen_addr: String,
    pub egress_id: String,
    pub last_error: Option<String>,
}
```

> 注：契约形状约束实现与测试；命名可微调，语义与归因必须保持。

## 行为契约

| ID | 场景 | 预期 |
|----|------|------|
| C-001 | 合法配置启动入口 | 监听成功，`status.state=Running`，暴露 listen/egress |
| C-002 | 非法监听地址/缺失配置启动 | 返回 `EntryError`，状态不进入 `Running`（无半启动） |
| C-003 | CONNECT 请求经可用出口转发 | 目标连接经 `EgressConnector` 建立，客户端收到成功隧道响应与目标数据 |
| C-004 | 普通 HTTP 代理请求经可用出口转发 | 请求语义保持不变，响应返回客户端 |
| C-005 | 出口不可用 | 返回 `EgressError`/对客户端明确失败，不直连目标（Fail Closed） |
| C-006 | 目标不可达（出口可用） | 返回 `TargetError`（可区分于出口错误） |
| C-007 | 停止入口 | 停止后不接受新连接，状态 `Stopped` |
| C-008 | 10 个并发请求 | 各请求独立成功/失败，无跨请求混淆 |
| C-009 | 数据最小化 | 错误/状态不含请求正文、凭据、本地账号标识 |

## 非目标

- SOCKS5 入口。
- 多出口选择/轮换/负载均衡。
- 远程管理 API 与用户认证。
- TLS 解密/MITM。
- 持久化日志与审计平台。
