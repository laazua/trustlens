# 快速开始：网关入口按 Domain 路由出口

## 前置条件

- Rust stable 工具链（edition 2024）
- 在仓库根目录执行

## 1. 运行网关入口测试

```bash
cargo test -p gateway-entry
```

预期：Domain 路由、Fail Closed、CONNECT/HTTP 兼容、生命周期/并发回归全部通过。

## 2. 运行全工作区回归

```bash
cargo test
```

预期：`proxy-access`、`gateway-entry`、`egress-binding`、`domain-egress-policy` 全部通过。

## 3. 最小验收思路（实现后）

```rust
use std::collections::HashMap;
use domain_egress_policy::{DomainEgressPolicy, DomainEgressRule};
use gateway_entry::{EgressBinding, GatewayEntry, RoutedGatewayEntryConfig};

let policy = DomainEgressPolicy {
    rules: vec![
        DomainEgressRule { id: "r1".into(), pattern: "a.example".into(), egress_binding_id: "eg-a".into() },
        DomainEgressRule { id: "r2".into(), pattern: "b.example".into(), egress_binding_id: "eg-b".into() },
    ],
    default_egress_binding_id: None,
};

let cfg = RoutedGatewayEntryConfig {
    listen_addr: "127.0.0.1:0".into(),
    policy,
    egresses: vec![
        EgressBinding::http_proxy("eg-a", "http://127.0.0.1:8081"),
        EgressBinding::http_proxy("eg-b", "http://127.0.0.1:8082"),
    ],
    max_connections: 128,
};

let mut connectors = HashMap::new();
connectors.insert("eg-a".into(), fake_egress_a);
connectors.insert("eg-b".into(), fake_egress_b);
let mut entry = GatewayEntry::new(cfg, connectors).unwrap();
entry.start().await.unwrap();
// 访问 a.example -> eg-a；访问 b.example -> eg-b；访问 c.example -> Fail Closed
```

## 4. 范围确认

- 本 quickstart 验证 Domain 路由与 Fail Closed，不验证热更新/健康检查。
- 真实代理链路可复用 `gateway-entry` 既有 mock target/egress 测试模式。
