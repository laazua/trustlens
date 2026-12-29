# 实施计划：候选出口选择适配器

**分支**：`021-candidate-selector-adapters` | **日期**：2026-12-29 | **规格**：`/specs/021-candidate-selector-adapters/spec.md`

## 摘要

在 `gateway-entry` 增加两个适配器：将 `egress-rotation::RotationPolicy` 与 `egress-load-balance::LoadBalancer` 适配为 `CandidateSelector`；选中项置前、其余保持原序；空候选返回空列表（Fail Closed）。

## 技术背景

- Rust stable / edition 2024
- 依赖：`gateway-entry` 增加 `egress-rotation`、`egress-load-balance` path dep
- 测试：`cargo test -p gateway-entry`、`cargo test`

## 宪章检查

通过。

## 项目结构

```text
crates/gateway-entry/Cargo.toml
crates/gateway-entry/src/adapters.rs      # 新增
crates/gateway-entry/src/lib.rs            # 导出
crates/gateway-entry/tests/candidate_selection.rs 或新测试文件
```
