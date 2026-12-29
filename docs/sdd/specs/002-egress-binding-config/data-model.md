# 数据模型：出口绑定配置模型

## 实体：EgressBinding（出口绑定）

表示一个可被网关引用的出口定义。

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `id` | String，非空，trim 后非空，配置内唯一 | 绑定稳定标识 |
| `kind` | `EgressKind` 枚举 | 出口类型；本期为 `HttpProxy` |
| `endpoint` | String，非空，符合 `kind` 格式规则 | 出口端点；本期为 `http://host:port` |
| `enabled` | bool | 是否可被选择；`false` 时不可用于转发选择 |

**校验规则**：
- `id` 为空/空白 -> `BindingConfigError::InvalidField { field: "bindings[].id", ... }`
- `id` 重复 -> `BindingConfigError::DuplicateId { id }`
- `endpoint` 为空/非法/非 http/缺端口/含嵌入凭据 -> `BindingConfigError::InvalidField { field: "bindings[].endpoint", ... }`
- 同端点多 id：允许（本期不视为错误）

## 实体：EgressBindingsConfig（出口绑定配置集）

表示一组出口绑定的配置集合。

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `bindings` | `Vec<EgressBinding>` | 绑定列表，可包含多个条目 |

**校验规则**：
- 可为空集合（配置结构合法）；但按 id 选择时可能找不到目标。
- 校验时逐条检查字段，并检查 id 唯一性。

## 实体：BindingSelection（绑定选择结果）

表示按 `id` 选择绑定的结果（逻辑实体，不要求单独持久化）。

| 情况 | 结果 |
|------|------|
| 找到且 `enabled=true` | 返回对应 `EgressBinding` |
| 找到但 `enabled=false` | `BindingSelectionError::Disabled { id }` |
| 未找到 | `BindingSelectionError::NotFound { id }` |
| 配置本身非法 | `BindingSelectionError::InvalidConfig { source }`（或由校验接口直接返回配置错误） |

## 状态/生命周期

```text
Declared（配置声明）
  -> Validated（校验通过）
  -> Selectable（enabled=true，可按 id 解析）
  -> Disabled（enabled=false，解析时 Fail Closed）

Declared（配置声明）
  -> Invalid（校验失败，含字段定位错误）
```

## 关系

- `EgressBindingsConfig` 1 --- * `EgressBinding`。
- `BindingResolver` 按 `id` 从 `EgressBindingsConfig` 解析出一个启用的 `EgressBinding`；不修改配置。
