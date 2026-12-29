# 实施计划：网关地理策略与节点注册表接线

**分支**：`020-gateway-geo-registry-wiring` | **日期**：2026-12-29 | **规格**：`/specs/020-gateway-geo-registry-wiring/spec.md`

## 摘要

最小接线：`egress-binding::NodeRecord` 增加可选地理元数据；`gateway-entry` 增加 `GeoFilterConfig`（复用 `egress-geo-policy` 类型）并在候选构建后、`CandidateSelector` 前按地理规则过滤；无匹配 Fail Closed。

## 技术背景

- Rust stable / edition 2024
- 依赖：`gateway-entry` 新增 `egress-geo-policy` path dep；复用 `egress-binding`
- 测试：`cargo test -p egress-binding -p gateway-entry`、`cargo test`

## 宪章检查

通过（独立库复用、trait/接口边界清晰、TDD、回归）。

## 项目结构

```text
crates/egress-binding/src/registry.rs   # NodeRecord 增加可选 geo 字段
crates/egress-binding/tests/registry.rs  # 回归
crates/gateway-entry/Cargo.toml          # dep egress-geo-policy
crates/gateway-entry/src/model.rs        # GeoFilterConfig + 字段
crates/gateway-entry/src/proxy.rs        # geo 过滤
crates/gateway-entry/src/entry.rs        # 透传
crates/gateway-entry/tests/geo_filter.rs # 回归
```
