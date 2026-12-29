# 研究：出口 IP 管理

## 决策 1：复用现有 crate

- **Decision**：在 `crates/egress-binding` 中扩展，而非新建 crate。
- **Rationale**：EG-002 与现有绑定/节点信息同域；避免重复模型。
- **Alternatives considered**：新 crate：增加模型重复与依赖。

## 决策 2：不破坏现有 `EgressBinding`

- **Decision**：新增 `NodeRecord`/`EgressNodeRegistry`，不修改现有 `EgressBinding` 字段。
- **Rationale**：避免破坏既有调用与测试。
- **Alternatives considered**：给 `EgressBinding` 加字段：破坏 struct literal。

## 决策 3：出口 IP 校验

- **Decision**：使用 `std::net::IpAddr` 解析校验出口 IP。
- **Rationale**：标准库、确定性、无新依赖。
- **Alternatives considered**：正则：易错。

## 决策 4：重复处理

- **Decision**：重复节点标识登记拒绝（Fail Closed），不静默覆盖。
- **Rationale**：防止配置被意外覆盖。
