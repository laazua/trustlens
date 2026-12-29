# 契约：domain-egress-policy API

## 目标

定义 `domain-egress-policy` crate 的公共接口契约，供后续路由/入口集成按 trait 使用。

## 公共类型

```rust
pub struct DomainEgressRule {
    pub id: String,
    pub pattern: String,
    pub egress_binding_id: String,
}

pub struct DomainEgressPolicy {
    pub rules: Vec<DomainEgressRule>,
    pub default_egress_binding_id: Option<String>,
}

pub struct EgressResolution {
    pub egress_binding_id: String,
    pub matched_rule_id: Option<String>,
    pub match_kind: MatchKind,
    pub matched_pattern: Option<String>,
}

pub enum MatchKind {
    Exact,
    SuffixWildcard,
    Default,
}

pub trait DomainPolicyResolver {
    fn resolve(&self, domain: &str) -> Result<EgressResolution, DomainResolutionError>;
}
```

（签名为契约级示意；实现可补充构造器、派生 trait、校验入口，但不得破坏语义。）

## 契约要求

- **C-001（规则模型）**：规则必须包含 `id`、`pattern`、`egress_binding_id`。
- **C-002（校验入口）**：必须提供策略校验能力；非法配置返回 `DomainPolicyConfigError`。
- **C-003（确定性匹配）**：精确匹配优先于后缀通配；多个后缀命中时选择最具体（最长规范化模式）；默认出口仅在无规则命中时使用。
- **C-004（Fail Closed）**：无命中且无默认出口时返回 `NoMatch`；非法 Domain 返回 `InvalidDomain`；不得回退任意出口。
- **C-005（可解释）**：成功结果必须携带 `match_kind`，规则命中时携带 `matched_rule_id` 与 `matched_pattern`。
- **C-006（规范化）**：Domain 匹配大小写无关；接受末尾单点规范化；拒绝空白/含 scheme/含路径/含端口等非法输入。
- **C-007（冲突拒绝）**：重复规范化 pattern 必须被拒绝。
- **C-008（独立性）**：crate 不依赖 `gateway-entry`、不依赖网络连接。

## 错误契约

```rust
pub enum DomainPolicyConfigError {
    InvalidField { field: String, reason: String },
    DuplicatePattern { pattern: String },
}

pub enum DomainResolutionError {
    NoMatch { domain: String },
    InvalidDomain { domain: String, reason: String },
    InvalidPolicy { source: DomainPolicyConfigError },
}
```

## 测试契约

- 精确规则命中返回对应出口与 Exact。
- 后缀通配命中返回对应出口与 SuffixWildcard；精确优先于后缀。
- 无命中无默认返回 `NoMatch`；有默认返回 Default。
- 非法 Domain/非法 pattern/重复 pattern 被拒绝。
- 大小写与末尾点不影响匹配。
