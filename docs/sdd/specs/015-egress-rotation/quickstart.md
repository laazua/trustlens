# 快速开始：出口轮换

## 前置条件

- Rust stable 工具链（edition 2024）
- 在仓库根目录执行

## 1. 运行 egress-rotation 测试

```bash
cargo test -p egress-rotation
```

## 2. 运行全工作区回归

```bash
cargo test
```

预期：workspace 全部通过（`proxy-access` 的 ignored 测试除外）。
