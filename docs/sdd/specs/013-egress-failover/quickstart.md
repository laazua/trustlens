# 快速开始：出口故障切换

## 前置条件

- Rust stable 工具链（edition 2024）
- 在仓库根目录执行

## 1. 运行 gateway-entry 故障切换测试

```bash
cargo test -p gateway-entry --test failover
```

## 2. 运行全工作区回归

```bash
cargo test
```

预期：workspace 全部通过（`proxy-access` 的 ignored 测试除外）。
