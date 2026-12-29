# 任务：地理位置策略

**输入**：来自 `/specs/018-egress-geo-policy/` 的设计文档  
**前置条件**：`plan.md`（必需）、`spec.md`（必需）、`research.md`、`data-model.md`、`contracts/`、`quickstart.md`

**测试**：必需（TDD/回归保障）。先写测试，再实现，最后回归。

## 阶段 1：初始化

- [x] T001 创建 `crates/egress-geo-policy/Cargo.toml`、`crates/egress-geo-policy/src/lib.rs` 并在 `Cargo.toml` 注册 workspace 成员
- [x] T002 运行 `cargo test -p egress-geo-policy` 建立空 crate 基线

## 阶段 2：基础能力

- [x] T003 在 `crates/egress-geo-policy/src/model.rs`、`crates/egress-geo-policy/src/selector.rs`、`crates/egress-geo-policy/src/lib.rs` 定义并导出 `GeoNode`/`GeoRule`/`GeoSelection`/`GeoSelector`（见 `data-model.md`：`GeoNode.id`、`GeoNode.country_code`、`GeoNode.region`、`GeoRule.country_code`、`GeoRule.region`、`GeoSelection.matched_node_ids`、`GeoSelector.select(&self, nodes: &[GeoNode], rule: &GeoRule)`）

## 阶段 3：用户故事 1 - 按国家/区域选择出口（优先级：P1）🎯 MVP

**独立测试**：按国家/区域匹配返回候选；无匹配 Fail Closed

- [x] T004 [US1] 在 `crates/egress-geo-policy/tests/geo.rs` 编写国家/区域匹配、大小写不敏感、无匹配 Fail Closed 回归测试（见 `data-model.md`：`GeoNode.country_code`、`GeoRule.country_code`、`GeoSelection.matched_node_ids`）
- [x] T005 [US1] 在 `crates/egress-geo-policy/src/selector.rs` 实现默认 `GeoSelector` 匹配逻辑（见 `data-model.md`：`GeoSelector.select(&self, nodes: &[GeoNode], rule: &GeoRule)`、`GeoSelection.matched_node_ids`）
- [x] T006 [US1] 运行 `cargo test -p egress-geo-policy --test geo` 修复到绿灯

## 阶段 4：用户故事 2 - 地理规则与节点元数据可校验（优先级：P2）

**独立测试**：非法国家代码/空字段被拒绝

- [x] T007 [US2] 在 `crates/egress-geo-policy/tests/geo.rs` 编写非法 `GeoRule.country_code`/`GeoNode.country_code` 与空 `GeoNode.id` 拒绝回归测试（见 `data-model.md`：`GeoNode.id`、`GeoNode.country_code`、`GeoRule.country_code`）
- [x] T008 [US2] 在 `crates/egress-geo-policy/src/selector.rs` 实现校验与 Fail Closed 错误路径（见 `data-model.md`：`GeoNode.country_code`、`GeoRule.country_code`）
- [x] T009 [US2] 运行 `cargo test -p egress-geo-policy --test geo` 修复到绿灯

## 阶段 5：用户故事 3 - 策略可扩展（优先级：P3）

**独立测试**：自定义 selector 可替换

- [x] T010 [US3] 在 `crates/egress-geo-policy/tests/geo.rs` 编写自定义 `GeoSelector` 替换回归测试（见 `data-model.md`：`GeoSelector.select(&self, nodes: &[GeoNode], rule: &GeoRule)`）
- [x] T011 [US3] 在 `crates/egress-geo-policy/src/selector.rs`、`crates/egress-geo-policy/src/lib.rs` 校正 trait 导出与边界（见 `data-model.md`：`GeoSelector.select(&self, nodes: &[GeoNode], rule: &GeoRule)`）
- [x] T012 [US3] 运行 `cargo test -p egress-geo-policy --test geo` 修复到绿灯

## 阶段 6：完善与横切关注点

- [x] T013 [P] 对照 `specs/018-egress-geo-policy/quickstart.md` 核对验收命令与范围说明
- [x] T014 运行 `cargo test -p egress-geo-policy` 与 `cargo test` 完成全工作区回归

## 依赖关系与执行顺序

- 阶段1→2→3(US1 MVP)→4(US2)→5(US3)→6
- T013 可在测试稳定后并行核对

## 实施策略

- MVP：完成到 T006
- 增量：校验/替换/回归

## 备注

- 受约束字段已引用 `data-model.md` 的 `Entity.field`
- 本期不接入转发路径，不含 GeoIP 实测定位
