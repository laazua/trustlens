# 快速开始：出口白名单

## 前置条件

- Rust stable 工具链（edition 2024）
- 在仓库根目录执行

## 1. 运行 allowlist 单测

```bash
cargo test -p domain-egress-policy --test allowlist
```

## 2. 运行 gateway-entry allowlist 集成测试

```bash
cargo test -p gateway-entry --test allowlist
```

## 3. 运行全量回归

```bash
cargo test
```

预期：workspace 全部通过（`proxy-access` 的 ignored 测试除外）。

## 4. 最小验收思路（实现后）

1. 配置 allowlist 包含 `allowed.example`。
2. 请求 `allowed.example` 成功。
3. 请求 `blocked.example` 被 403 拒绝，且目标侧无命中。
4. 配置空 allowlist 时所有请求被拒绝。

## 5. 范围确认

- 不验证 IP/CIDR/端口/路径白名单。
- 不验证动态远程下发。
