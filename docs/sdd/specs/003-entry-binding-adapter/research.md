# 研究：入口与出口绑定模型集成

## 决策 1：单向依赖 `gateway-entry -> egress-binding`

- **Decision**：`gateway-entry` 增加对 `egress-binding` 的 workspace 依赖；`egress-binding` 不依赖 `gateway-entry`。
- **Rationale**：保持独立库边界（宪章 I），同时让绑定语义有唯一权威来源（FR-006/SC-004）。
- **Alternatives considered**：
  - 反向依赖（egress-binding 依赖 gateway-entry）：错误方向，破坏模型独立性。
  - 抽出第三个 crate：当前规模过度设计。

## 决策 2：保留 gateway-entry 公共类型，委托校验

- **Decision**：保留 `gateway_entry::EgressBinding/EgressKind/GatewayEntryConfig` 现有类型与构造方式；`validate_egress` 内部转换为 `egress_binding::EgressBinding` 并调用其校验。
- **Rationale**：满足 FR-004（既有行为/调用方式不回归），同时满足 FR-001/FR-002/FR-006（统一规则）。
- **Alternatives considered**：
  - 删除 gateway-entry 绑定类型并直接复用 egress-binding 类型：API 破坏大，超出小步集成范围。
  - 保留双份校验逻辑：违反 FR-006。

## 决策 3：提供显式适配入口

- **Decision**：提供从 `egress_binding::EgressBinding` 构造/转换 gateway-entry 绑定的显式方法（如 `TryFrom<egress_binding::EgressBinding>` 或 `from_egress_binding`），并允许从已校验绑定构造入口配置。
- **Rationale**：给调用方一条“统一模型 -> 入口配置”的清晰路径，便于后续接线。
- **Alternatives considered**：
  - 只做内部委托不暴露适配：可行但集成价值不足，调用方仍手工拼两套类型。

## 决策 4：字段名映射保持兼容

- **Decision**：将 `egress-binding` 的字段错误（`bindings[].id` / `bindings[].endpoint` / duplicate id）映射为 gateway-entry 既有字段命名（`egress.id` / `egress.endpoint`）。
- **Rationale**：现有测试与调用方依赖 `egress.*` 字段定位；保持兼容同时统一规则。
- **Alternatives considered**：
  - 直接透传 `bindings[].*`：会破坏现有错误契约。

## 决策 5：禁用绑定在入口接入时 Fail Closed

- **Decision**：当入口配置引用禁用绑定（`enabled=false`）时拒绝启动/拒绝配置，返回可定位错误。
- **Rationale**：FR-003/SC-002；与 egress-binding 的 Fail Closed 语义一致。
- **Alternatives considered**：
  - 忽略 enabled 字段：与统一模型冲突。

## 决策 6：不改变网络数据面

- **Decision**：仅改配置/校验/适配层；`proxy.rs` 转发逻辑不变。
- **Rationale**：最小风险，满足 FR-004。
- **Alternatives considered**：
  - 顺手重构 proxy：无必要风险。
