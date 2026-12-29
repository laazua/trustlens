# 研究：出口绑定配置模型

## 决策 1：独立 crate，且不接线 `gateway-entry`

- **Decision**：新增 `crates/egress-binding` 独立库；本期不修改 `gateway-entry`。
- **Rationale**：规格 FR-007 要求模型独立于具体网络实现；宪章 I 要求独立库。`gateway-entry` 已有自己的 `EgressBinding`，直接改动会扩大范围并引入跨 crate 回归风险。先交付稳定模型/校验/选择，再做小步适配。
- **Alternatives considered**：
  - 直接修改 `gateway-entry::model`：范围小但破坏“独立库”边界，且把配置模型耦合进入口。
  - 在 `gateway-entry` 中加依赖并替换类型：可行但属于接线变更，本期不需要。

## 决策 2：端点校验复用 `url` 语义，规则与当前网关保持一致

- **Decision**：`http_proxy` 端点必须是合法 URL、scheme 为 `http`、包含 host 与显式端口、不包含嵌入凭据。
- **Rationale**：与现有 `gateway-entry` 的校验规则一致（`crates/gateway-entry/src/validate.rs`），避免后续接线出现语义漂移；`url` 已在 workspace 中使用。
- **Alternatives considered**：
  - 手写字符串解析：更少依赖但边界情况多，容易与现有行为不一致。
  - 允许 https/socks5：超出本期 spec（仅要求覆盖 `http_proxy`）。

## 决策 3：选择能力用 trait 抽象

- **Decision**：定义 `BindingResolver` trait（按 id 解析启用绑定），提供基于 `EgressBindingsConfig` 的默认实现。
- **Rationale**：满足宪章 II（面向接口开发）；后续可替换为从文件/远端加载或带策略的 resolver，而不改调用方。
- **Alternatives considered**：
  - 仅提供裸函数：能用但不利于替换与测试替身。
  - 返回 `Option`：丢失失败原因，不满足 FR-004/FR-006 的可定位错误要求。

## 决策 4：Fail Closed 错误模型

- **Decision**：校验错误与选择错误分开建模（`BindingConfigError` / `BindingSelectionError`）；禁用/不存在/非法配置均显式报错，不回退。
- **Rationale**：对应 FR-004/FR-006 与 spec 边界情况；调用方可区分“配置坏了”与“选择失败”。
- **Alternatives considered**：
  - 单一错误枚举：简单但语义混杂。
  - 自动跳过禁用绑定选下一个：违反 Fail Closed。

## 决策 5：不绑定持久化格式

- **Decision**：本期只定义 Rust 结构与校验/选择语义，不引入 serde/YAML/JSON 解析。
- **Rationale**：spec 假设明确“不在本期强绑定”；避免过度设计。
- **Alternatives considered**：
  - 直接支持 YAML/JSON：便利但引入格式与依赖决策，超出本期最小范围。

## 决策 6：`id` 规则

- **Decision**：`id` 必须非空且 trim 后非空；配置内唯一；允许同一端点被多个 id 复用（本期不禁止）。
- **Rationale**：满足 FR-003；端点复用可能用于后续不同策略标签，当前不引入歧义风险。
- **Alternatives considered**：
  - 限制 id 字符集：可更严，但 spec 仅要求非空/可定位；可在后续策略层收紧。
  - 禁止端点复用：当前无明确需求。
