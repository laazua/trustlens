# 快速开始：应用流量隔离

## 前置条件

- Rust stable 工具链（edition 2024）
- 在仓库根目录执行

## 1. 运行 app-isolation 测试

```bash
cargo test -p app-isolation
```

预期：通道配置校验、双通道隔离、跨通道 Fail Closed、并发隔离回归测试通过。

## 2. 运行全工作区回归

```bash
cargo test
```

预期：workspace 全部通过（`proxy-access` 的 ignored 测试除外）。

## 3. 最小验收思路（实现后）

1. 构造两个 `ApplicationIsolationChannelConfig`：`app-a` 监听 `127.0.0.1:0` 绑定出口 A，`app-b` 监听 `127.0.0.1:0` 绑定出口 B。
2. 为两个通道注入各自独立的 connector 映射（出口 A/B 指向不同 Mock 目标）。
3. 分别通过 `app-a`、`app-b` 的监听地址发送 HTTP 代理请求。
4. 断言：`app-a` 请求只命中出口 A，`app-b` 请求只命中出口 B。
5. 将 `app-a` connector 置为失败，验证 `app-a` 返回明确错误且 `app-b` 仍成功；无跨通道回退。

## 4. 范围确认

- 不验证 OS 级网络命名空间/进程级透明代理。
- 不验证动态热更新。
- 不验证浏览器指纹/Cookie 隔离（属于后续 TI/其他模块）。
