# 快速开始：目标站点信息泄露防护

## 前置条件

- Rust stable 工具链（edition 2024）
- 在仓库根目录执行

## 1. 运行 gateway-entry 测试

```bash
cargo test -p gateway-entry
```

预期：泄露头剥离、业务头保留、CONNECT 不注入及既有路由/生命周期回归通过。

## 2. 运行全工作区回归

```bash
cargo test
```

预期：workspace 全部通过（`proxy-access` 的 ignored 测试除外）。

## 3. 最小验收思路（实现后）

1. 启动带 MockHttpTarget 的 gateway-entry。
2. 发送包含 `X-Forwarded-For: 1.2.3.4`、`X-Real-IP: 1.2.3.4`、`Forwarded: for=1.2.3.4`、`Proxy-Authorization: Basic abc` 的 HTTP 代理请求。
3. 断言目标站点收到的请求不含上述头，但包含 `X-Custom: ok` 与原始 body。
4. 发起 CONNECT 请求并透传数据，断言响应无额外身份头且数据完整。

## 4. 范围确认

- 不验证 HTTPS 隧道内部明文头改写（隧道内不可见）。
- 不验证浏览器指纹/Cookie 匿名化。
