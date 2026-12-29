# 契约：gateway-entry 与 egress-binding 集成

## 目标

定义 `gateway-entry` 消费 `egress-binding` 权威绑定模型时的兼容与行为契约。

## C-001：兼容构造

- `gateway_entry::GatewayEntryConfig::new(...)` 与 `gateway_entry::EgressBinding::http_proxy(...)` 保持可用。
- 既有调用方不需要修改构造代码即可编译（除非依赖被移除的重复校验细节）。

## C-002：权威校验

- 入口对出口绑定的合法性判定 MUST 委托 `egress-binding` 的校验规则。
- `id`、`endpoint` 的非法情况以 `egress-binding` 为准；入口负责字段名映射与 `EntryError` 映射。

## C-003：适配入口

- 必须提供从 `egress_binding::EgressBinding` 到 `gateway_entry::EgressBinding` 的显式适配（如 `TryFrom`/`From`/命名构造函数，任选其一并导出）。
- 适配后的绑定可用于 `GatewayEntryConfig`。

## C-004：禁用绑定拒绝

- `enabled=false` 的绑定用于入口配置时，入口 MUST 拒绝（Fail Closed），不得启动或转发。

## C-005：错误映射

- 非法绑定映射为 `EntryError::InvalidConfig`。
- 字段定位保持入口契约：`egress.id` / `egress.endpoint`（兼容既有测试与调用方）。
- 错误信息不得回显嵌入凭据。

## C-006：行为不回归

- 既有 `gateway-entry` 测试（转发、生命周期、Fail Closed、并发）保持通过。
- 新增集成测试至少覆盖：从 `egress-binding` 模型适配后可启动转发；禁用绑定被拒绝；非法端点仍被拒绝。

## 非目标

- 不新增多出口选择/轮换/Domain 策略。
- 不改变 `EgressConnector` trait 与 proxy 转发路径。
