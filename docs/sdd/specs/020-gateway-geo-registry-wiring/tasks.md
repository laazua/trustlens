# 任务：网关地理策略与节点注册表接线

**输入**：来自 `/specs/020-gateway-geo-registry-wiring/` 的设计文档  
**前置条件**：`plan.md`（必需）、`spec.md`（必需）、`research.md`、`data-model.md`、`contracts/`、`quickstart.md`

**测试**：必需（TDD/回归保障）。

## 阶段 1：初始化

- [x] T001 运行 `cargo test -p egress-binding -p gateway-entry` 确认基线通过

## 阶段 2：基础能力

- [x] T002 在 `crates/egress-binding/src/registry.rs`、`crates/egress-binding/src/lib.rs` 为 `NodeRecord` 增加可选地理字段并更新构造/校验（见 `data-model.md`：`NodeRecord.country_code`、`NodeRecord.region`）
- [x] T003 在 `crates/gateway-entry/Cargo.toml`、`crates/gateway-entry/src/model.rs`、`crates/gateway-entry/src/lib.rs` 增加 `GeoFilterConfig` 与 `RoutedGatewayEntryConfig.geo_filter`（见 `data-model.md`：`GeoFilterConfig.rule`、`GeoFilterConfig.nodes`、`RoutedGatewayEntryConfig.geo_filter`）

## 阶段 3：用户故事 1 - 按地理规则过滤转发候选（优先级：P1）🎯 MVP

- [x] T004 [US1] 在 `crates/gateway-entry/tests/geo_filter.rs` 编写地理过滤生效/无匹配 Fail Closed/未配置兼容回归测试（见 `data-model.md`：`GeoFilterConfig.rule`、`GeoFilterConfig.nodes`、`RoutedGatewayEntryConfig.geo_filter`）
- [x] T005 [US1] 在 `crates/gateway-entry/src/proxy.rs`、`crates/gateway-entry/src/entry.rs` 接入地理过滤（build_candidates -> geo filter -> candidate_selector）（见 `data-model.md`：`GeoFilterConfig.rule`、`GeoFilterConfig.nodes`）
- [x] T006 [US1] 运行 `cargo test -p gateway-entry --test geo_filter` 修复到绿灯

## 阶段 4：用户故事 2 - 节点注册表承载地理元数据（优先级：P2）

- [x] T007 [US2] 在 `crates/egress-binding/tests/registry.rs` 更新/新增地理元数据登记查询回归测试（见 `data-model.md`：`NodeRecord.country_code`、`NodeRecord.region`）
- [x] T008 [US2] 在 `crates/egress-binding/src/registry.rs` 完善可选地理字段的校验与存储（见 `data-model.md`：`NodeRecord.country_code`、`NodeRecord.region`）
- [x] T009 [US2] 运行 `cargo test -p egress-binding --test registry` 修复到绿灯

## 阶段 5：完善与横切关注点

- [x] T010 [P] 对照 `specs/020-gateway-geo-registry-wiring/quickstart.md` 核对验收命令与范围说明
- [x] T011 运行 `cargo test` 完成全工作区回归

## 依赖关系与执行顺序

- 阶段1→2→3(US1 MVP)→4(US2)→5

## 备注

- 受约束字段已引用 `data-model.md` 的 `Entity.field`
- 无匹配/非法地理配置 Fail Closed；未配置时兼容
