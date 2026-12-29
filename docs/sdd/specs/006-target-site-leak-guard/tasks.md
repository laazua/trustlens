# 任务：目标站点信息泄露防护

**输入**：来自 `/specs/006-target-site-leak-guard/` 的设计文档  
**前置条件**：`plan.md`（必需）、`spec.md`（必需）、`research.md`、`data-model.md`、`contracts/`、`quickstart.md`

**测试**：必需（宪章要求 TDD；每个新增行为必须有回归测试）。先写失败测试（红灯），再实现（绿灯），最后回归。

**组织方式**：按用户故事分组，使每个故事都能独立实现和测试。

## 格式：`[ID] [P?] [Story] 描述`

- **[P]**：可并行执行（不同文件，且无未完成依赖）
- **[Story]**：任务所属用户故事（`[US1]`、`[US2]`、`[US3]`）
- 每个任务都包含准确文件路径

## 路径约定

- 入口库：`crates/gateway-entry/src/proxy.rs`
- 测试：`crates/gateway-entry/tests/`

## 阶段 1：初始化（共享基础设施）

**目的**：确认基线与测试落点

- [x] T001 确认 `crates/gateway-entry/src/proxy.rs` 当前 HTTP 头重写位置与 `crates/gateway-entry/tests/` 现有测试基线（运行 `cargo test -p gateway-entry`）

---

## 阶段 2：基础能力（阻塞前置条件）

**目的**：建立可复用的头净化判断能力

- [x] T002 在 `crates/gateway-entry/src/proxy.rs` 增加请求头净化辅助函数（按 `data-model.md`：`HeaderSanitizationPolicy.stripped_headers`、`HeaderSanitizationPolicy.preserve_unknown` 定义大小写不敏感剥离清单）

**检查点**：净化函数可被 HTTP 转发路径调用

---

## 阶段 3：用户故事 1 - 阻止代理请求向目标站点泄露本机身份信息（优先级：P1）🎯 MVP

**目标**：HTTP 代理转发时移除泄露/代理控制头

**独立测试**：带泄露头的请求经网关后，目标站点捕获请求不含这些头

### 用户故事 1 的测试（先写失败测试）⚠️

- [x] T003 [US1] 在 `crates/gateway-entry/tests/leak_guard.rs` 编写 HTTP 代理请求剥离 `X-Forwarded-For`/`X-Real-IP`/`Forwarded`/`Via`/`Client-IP`/`True-Client-IP`/`Proxy-Authorization` 的失败测试（见 `data-model.md`：`HeaderSanitizationPolicy.stripped_headers`）
- [x] T004 [US1] 在 `crates/gateway-entry/tests/leak_guard.rs` 编写大小写不敏感与重复泄露头全部移除的失败测试（见 `data-model.md`：`SanitizedRequest.headers`）

### 用户故事 1 的实现

- [x] T005 [US1] 在 `crates/gateway-entry/src/proxy.rs` 将净化函数接入 HTTP 转发头重写路径，移除剥离清单头（见 `data-model.md`：`HeaderSanitizationPolicy.stripped_headers`、`SanitizedRequest.headers`）
- [x] T006 [US1] 运行 `cargo test -p gateway-entry --test leak_guard` 修复到绿灯

**检查点**：US1 可独立通过

---

## 阶段 4：用户故事 2 - 保持正常请求可用（优先级：P2）

**目标**：业务头与 body 保留，请求仍可用

**独立测试**：带业务头/body 的请求转发后目标站点收到正确内容

### 用户故事 2 的测试（先写失败测试）⚠️

- [x] T007 [US2] 在 `crates/gateway-entry/tests/leak_guard.rs` 编写业务头/body/Host 保留与补充的回归测试（见 `data-model.md`：`SanitizedRequest.method`、`SanitizedRequest.path`、`SanitizedRequest.headers`、`SanitizedRequest.body`）

### 用户故事 2 的实现

- [x] T008 [US2] 在 `crates/gateway-entry/src/proxy.rs` 校正净化逻辑确保非剥离头与 body 原样转发、缺失 Host 时补充（见 `data-model.md`：`SanitizedRequest.headers`、`SanitizedRequest.body`）
- [x] T009 [US2] 运行 `cargo test -p gateway-entry --test leak_guard` 修复到绿灯

**检查点**：US1 与 US2 可独立运行

---

## 阶段 5：用户故事 3 - CONNECT 隧道不引入额外身份泄露（优先级：P3）

**目标**：CONNECT 响应/隧道不注入身份信息

**独立测试**：CONNECT 建立与数据透传成功，响应无额外身份头

### 用户故事 3 的测试（先写失败测试）⚠️

- [x] T010 [US3] 在 `crates/gateway-entry/tests/leak_guard.rs` 编写 CONNECT 隧道不注入额外身份信息且字节透传的回归测试（见 `data-model.md`：`HeaderSanitizationPolicy.preserve_unknown`）

### 用户故事 3 的实现

- [x] T011 [US3] 在 `crates/gateway-entry/src/proxy.rs` 确认/最小调整 CONNECT 路径不注入敏感头（保持隧道透传）
- [x] T012 [US3] 运行 `cargo test -p gateway-entry --test leak_guard` 修复到绿灯

**检查点**：所有用户故事可独立工作

---

## 阶段 6：完善与横切关注点

**目的**：全量回归

- [x] T013 [P] 对照 `specs/006-target-site-leak-guard/quickstart.md` 核对验收命令
- [x] T014 运行 `cargo test -p gateway-entry` 与 `cargo test` 完成全工作区回归

---

## 依赖关系与执行顺序

### 阶段依赖

- **初始化（阶段 1）**：无依赖
- **基础能力（阶段 2）**：依赖阶段 1
- **US1（阶段 3）**：依赖阶段 2
- **US2（阶段 4）**：依赖 US1（同一转发路径）
- **US3（阶段 5）**：依赖阶段 2，可与 US2 并行但同测试文件建议顺序
- **完善（阶段 6）**：依赖所有故事完成

### 用户故事依赖

- **US1（P1）**：MVP，先交付
- **US2（P2）**：在 US1 基础上验证不破坏业务
- **US3（P3）**：验证 CONNECT 边界

### 并行机会

- T003/T004 同文件顺序编写
- T013 可与 T012 后并行准备

## 并行示例：用户故事 1

```bash
# 顺序编写用户故事 1 的失败测试（同文件）：
Task: "在 crates/gateway-entry/tests/leak_guard.rs 编写 HTTP 代理请求剥离泄露头的失败测试"
Task: "在 crates/gateway-entry/tests/leak_guard.rs 编写大小写不敏感与重复泄露头全部移除的失败测试"
```

## 实施策略

### MVP 优先（仅用户故事 1）

1. 完成阶段 1-2
2. 完成 US1（T003-T006）
3. **暂停并验证**：`cargo test -p gateway-entry --test leak_guard`
4. 确认泄露头剥离后再扩展兼容性与 CONNECT 验证

### 增量交付

1. 基础净化函数就绪
2. US1：剥离泄露头（MVP）
3. US2：业务头/body 保留
4. US3：CONNECT 不注入回归
5. 全工作区回归

## 备注

- 所有任务遵循 `- [x] T### [P?] [US?] ...` 格式
- 受约束字段已引用 `data-model.md` 的 `Entity.field`
- 不做 HTTPS MITM、不做 Cookie/指纹/JS 改写

## Phase 7: Convergence

- [x] T015 [US2] 在 `crates/gateway-entry/tests/leak_guard.rs` 补充“客户端未提供 Host 时网关补充正确目标 Host”回归测试，并确认转发请求包含预期 Host（见 `data-model.md`：`SanitizedRequest.headers`） per US2/AC3 (partial)
