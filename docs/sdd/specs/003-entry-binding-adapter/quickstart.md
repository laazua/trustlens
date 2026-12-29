# 快速开始：入口与出口绑定模型集成

## 前置条件

- Rust stable 工具链（edition 2024）
- 在仓库根目录执行

## 1. 回归基线（集成前后都应通过）

```bash
cargo test -p gateway-entry
cargo test -p egress-binding
```

预期：既有入口测试与绑定模型测试全部通过。

## 2. 集成验收：统一绑定模型可驱动入口

```bash
# 实现后运行新增集成测试（名称以 tasks.md 为准）
cargo test -p gateway-entry --test entry_lifecycle
```

预期包含（至少）：
- 从 `egress_binding::EgressBinding` 适配后的绑定可用于启动入口并完成转发。
- `enabled=false` 的绑定被入口拒绝（Fail Closed）。
- 非法端点（如缺端口/嵌入凭据）被拒绝，错误字段为 `egress.endpoint`。

## 3. 全工作区回归

```bash
cargo test
```

预期：`gateway-entry`、`egress-binding`、`proxy-access` 全部通过；无回归。

## 4. 范围确认

- 本 quickstart 只验证“绑定语义统一/适配/回归”。
- 不验证多出口路由、Domain 策略、轮换、健康检查。
