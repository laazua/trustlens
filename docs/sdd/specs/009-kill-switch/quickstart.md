# 快速开始：Kill Switch（断连阻断）

## 前置条件

- Rust stable 工具链（edition 2024）
- 在仓库根目录执行

## 1. 运行 Kill Switch 测试

```bash
cargo test -p gateway-entry --test kill_switch
```

预期：隧道不可用阻断、无直连回退、并发阻断、恢复后可转发测试通过。

## 2. 运行 gateway-entry 全量测试

```bash
cargo test -p gateway-entry
```

预期：既有生命周期/转发/路由/泄露防护/会话隔离回归通过。

## 3. 运行全工作区回归

```bash
cargo test
```

预期：workspace 全部通过（`proxy-access` 的 ignored 测试除外）。

## 4. 最小验收思路（实现后）

1. 配置一个出口指向不可用隧道目标。
2. 发起请求，断言返回明确阻断错误。
3. 并发发起多个请求，断言全部阻断且无直连命中。
4. 切换到可用隧道目标后再次请求，断言成功。

## 5. 范围确认

- 不验证 OS 全局防火墙/路由级 Kill Switch。
- 不验证真实 VPN 隧道控制面。
