# 契约：egress-binding API

## 目标

定义 `egress-binding` crate 的公共接口契约，供网关入口/后续出口管理模块按 trait 与模型集成。

## 公共类型

```rust
pub struct EgressBinding {
    pub id: String,
    pub kind: EgressKind,
    pub endpoint: String,
    pub enabled: bool,
}

pub enum EgressKind {
    HttpProxy,
}

pub struct EgressBindingsConfig {
    pub bindings: Vec<EgressBinding>,
}

pub trait BindingResolver {
    fn resolve(&self, id: &str) -> Result<EgressBinding, BindingSelectionError>;
}
```

（签名为契约级示意；实现可补充构造器、派生 trait、校验入口，但不得破坏上述语义。）

## 契约要求

- **C-001（模型完整）**：`EgressBinding` 必须暴露 `id/kind/endpoint/enabled` 四个字段语义。
- **C-002（多绑定）**：`EgressBindingsConfig` 必须能承载多个绑定。
- **C-003（校验入口）**：必须提供可调用的校验能力（如 `EgressBindingsConfig::validate()` / `ValidatedEgressBindings::try_new(...)`），非法配置返回 `BindingConfigError`。
- **C-004（字段可定位）**：校验错误必须能定位到字段或冲突 id（至少包含 `bindings[].id` / `bindings[].endpoint` / duplicate id 信息）。
- **C-005（选择语义）**：`BindingResolver::resolve` 仅返回 `enabled=true` 的绑定；不存在返回 `NotFound`；禁用返回 `Disabled`。
- **C-006（Fail Closed）**：resolver 不得在未命中/禁用/非法时回退到其他绑定。
- **C-007（无敏感泄露）**：错误信息不得回显端点中的嵌入凭据；涉及凭据的错误只说明“包含嵌入凭据”。
- **C-008（独立性）**：crate 不依赖 `gateway-entry` 或具体网络连接实现。

## 错误契约

```rust
pub enum BindingConfigError {
    InvalidField { field: String, reason: String },
    DuplicateId { id: String },
}

pub enum BindingSelectionError {
    NotFound { id: String },
    Disabled { id: String },
    InvalidConfig { source: BindingConfigError },
}
```

（字段名可按实现微调，但错误类别与可定位信息必须保留。）

## 测试契约

- 合法单/多绑定配置校验通过。
- 空 id、空 endpoint、非法 URL、缺端口、非 http scheme、嵌入凭据被拒绝。
- 重复 id 被拒绝并报告冲突 id。
- `resolve` 命中启用绑定返回完整定义。
- `resolve` 未命中返回 `NotFound`；禁用返回 `Disabled`；不回退。
