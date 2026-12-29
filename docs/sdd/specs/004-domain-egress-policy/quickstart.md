# 快速开始：按 Domain 绑定出口策略

## 前置条件

- Rust stable 工具链（edition 2024）
- 在仓库根目录执行

## 1. 运行库测试

```bash
cargo test -p domain-egress-policy
```

预期：策略校验、解析优先级、Fail Closed、边界回归测试全部通过。

## 2. 最小验收思路（实现后）

```rust
use domain_egress_policy::{DomainEgressPolicy, DomainEgressRule, DomainPolicyResolver, MatchKind};

let policy = DomainEgressPolicy {
    rules: vec![
        DomainEgressRule { id: "r1".into(), pattern: "api.example.com".into(), egress_binding_id: "eg-a".into() },
        DomainEgressRule { id: "r2".into(), pattern: "*.example.com".into(), egress_binding_id: "eg-b".into() },
    ],
    default_egress_binding_id: None,
};

policy.validate().unwrap();
let r = policy.resolve("api.example.com").unwrap();
assert_eq!(r.egress_binding_id, "eg-a");
assert_eq!(r.match_kind, MatchKind::Exact);

let r2 = policy.resolve("foo.example.com").unwrap();
assert_eq!(r2.egress_binding_id, "eg-b");
assert_eq!(r2.match_kind, MatchKind::SuffixWildcard);

assert!(policy.resolve("other.com").is_err()); // 无默认：Fail Closed
```

## 3. 范围确认

- 本 quickstart 验证策略模型/校验/解析，不发起网络连接。
- 不验证 DNS 拦截、真实代理接线或出口连通性。
