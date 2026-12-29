# 快速验证指南：正式网关入口

**功能**：`001-gateway-entry`  
**目的**：验证网关入口满足规格与宪章门禁。

## 前置条件

- Rust stable（`cargo`、`rustc`）。
- 本地可用端口（示例：`127.0.0.1:18080` 作为入口监听）。

## 1. 基线测试（实现后）

```bash
cargo test -p gateway-entry
```

**预期**：
- 单元测试与集成回归全部通过。
- 覆盖契约 C-001~C-009（见 `contracts/gateway-entry-api.md`）。

## 2. TDD 顺序（实施时）

1. 红灯：先写失败测试（生命周期/转发/Fail Closed/并发）。
2. 绿灯：最小实现使测试通过。
3. 重构：保持行为不变，整理模块边界。

## 3. 关键验收场景

### 3.1 启动与状态（US2, FR-001/002/005/006）

```bash
cargo test -p gateway-entry --test entry_lifecycle
```

**预期**：
- 合法配置启动后状态为 `Running`，含监听地址与出口标识。
- 非法配置启动失败且不进入 `Running`。
- 停止后状态为 `Stopped`，不再接受新连接。

### 3.2 经出口转发（US1, FR-003/004/010）

```bash
cargo test -p gateway-entry --test entry_forwarding
```

**预期**：
- CONNECT/HTTP 请求经 fake egress 到达本地目标服务并返回响应。
- 请求 path/query 原样保留。
- 10 个并发请求结果互不混淆。

### 3.3 Fail Closed（US3, FR-008/009/011）

```bash
cargo test -p gateway-entry --test entry_forwarding -- fail_closed
```

**预期**：
- 出口不可用时返回出口侧错误。
- 无本地直连回退。
- 错误信息不含请求正文/凭据/本地账号标识。

## 4. 手工冒烟（可选）

在实现提供最小示例二进制或测试夹具后：

```bash
# 终端 A：启动入口（示例参数以后续实现为准）
# 终端 B：通过入口访问目标
curl -x http://127.0.0.1:18080 https://example.com/
```

**预期**：返回目标响应；当出口不可用时请求失败且无直连回退。

## 验收对照

- 需求映射：`spec.md` 中 FR-001~FR-011
- 契约映射：`contracts/gateway-entry-api.md` 中 C-001~C-009
- 数据模型：`data-model.md`
