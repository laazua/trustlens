# 快速开始：会话隔离

## 前置条件

- Rust stable 工具链（edition 2024）
- 在仓库根目录执行

## 1. 运行 gateway-entry 会话隔离测试

```bash
cargo test -p gateway-entry --test session_isolation
```

预期：并发会话不串线、失败隔离、会话结束后可新建、容量不足 Fail Closed（失败即关闭）测试通过。

## 2. 运行 gateway-entry 全量测试

```bash
cargo test -p gateway-entry
```

预期：既有生命周期/转发/路由/泄露防护回归全部通过。

## 3. 运行全工作区回归

```bash
cargo test
```

预期：workspace 全部通过（`proxy-access` 的 ignored 测试除外）。

## 4. 最小验收思路（实现后）

1. 启动带两个目标的 gateway-entry。
2. 并发发起两个会话，分别请求目标 A/B，断言响应不串线。
3. 让一个会话目标失败，另一个会话正常，断言失败隔离。
4. 关闭会话后再发起新会话，断言可正常建立。
5. 将并发上限设为 1，占满后发起第二个会话，断言明确拒绝。

## 5. 范围确认

- 不验证浏览器 Cookie/Storage 隔离。
- 不验证 OS/进程级会话隔离。
- 不验证跨进程共享连接池（本期范围为代理连接会话）。
