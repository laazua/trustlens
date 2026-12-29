# 快速开始：出口绑定配置模型

## 前置条件

- Rust stable 工具链（支持 edition 2024）
- 在仓库根目录执行命令

## 1. 运行库测试（红绿后应全通过）

```bash
cargo test -p egress-binding
```

预期：配置校验、按 id 选择、边界/回归测试全部通过。

## 2. 最小使用示例（验收脚本思路）

```rust
use egress_binding::{
    BindingResolver, EgressBinding, EgressBindingsConfig, EgressKind,
};

let cfg = EgressBindingsConfig {
    bindings: vec![
        EgressBinding { id: "eg-us".into(), kind: EgressKind::HttpProxy, endpoint: "http://127.0.0.1:8081".into(), enabled: true },
        EgressBinding { id: "eg-backup".into(), kind: EgressKind::HttpProxy, endpoint: "http://127.0.0.1:8082".into(), enabled: false },
    ],
};

cfg.validate().unwrap();
let selected = cfg.resolve("eg-us").unwrap();
assert_eq!(selected.endpoint, "http://127.0.0.1:8081");
assert!(cfg.resolve("eg-backup").is_err()); // 禁用：Fail Closed
assert!(cfg.resolve("missing").is_err());   // 不存在：不回退
```

预期：启用绑定可解析；禁用/不存在返回明确错误。

## 3. 非法配置验收

```rust
use egress_binding::{EgressBinding, EgressBindingsConfig, EgressKind};

let bad = EgressBindingsConfig {
    bindings: vec![
        EgressBinding { id: "dup".into(), kind: EgressKind::HttpProxy, endpoint: "http://127.0.0.1:8081".into(), enabled: true },
        EgressBinding { id: "dup".into(), kind: EgressKind::HttpProxy, endpoint: "http://user:pass@127.0.0.1:8082".into(), enabled: true },
    ],
};

let err = bad.validate().unwrap_err();
println!("{err}");
```

预期：校验失败；错误可定位到重复 id 或非法 endpoint（含嵌入凭据被拒绝），且不回显凭据。

## 4. 范围确认

- 本 quickstart 验证的是**配置模型/校验/选择**，不发起真实网络连接。
- `gateway-entry` 接线不在本期；后续通过适配层消费本 crate。
