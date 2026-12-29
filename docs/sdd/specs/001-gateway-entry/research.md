# 研究：正式网关入口

**日期**：2026-12-28  
**功能**：`specs/001-gateway-entry/spec.md`

所有技术背景项已决策，无遗留 NEEDS CLARIFICATION。

## 决策 1：入口运行时

- **Decision**：使用 `tokio`（multi-thread runtime）+ `hyper` 1.x 实现本地 HTTP 代理入口。
- **Rationale**：满足并发连接（SC-005）与启动/停止生命周期控制；`hyper` 成熟支持 HTTP/1.1 服务端与 CONNECT 处理；避免手写 HTTP 解析。
- **Alternatives considered**：
  - 纯 `std::thread` + 手写 HTTP：代码量大、易错。
  - `tiny_http`：对 CONNECT 代理支持不足。

## 决策 2：入口协议范围（本期）

- **Decision**：本期支持 HTTP 代理入口的两类请求：`CONNECT`（HTTPS 隧道）与普通 HTTP 代理请求（绝对 URI 形式）。SOCKS5 不在本期。
- **Rationale**：覆盖浏览器/命令行常见代理配置；与规格假设一致。
- **Alternatives considered**：
  - 仅 CONNECT：实现更小，但普通 HTTP 代理请求不可用。
  - 含 SOCKS5：超出本期范围。

## 决策 3：出口抽象

- **Decision**：定义 `EgressConnector` trait，输入为目标地址与请求上下文，输出为到目标的双向字节流（或等价隧道句柄）。入口只依赖该 trait。
- **Rationale**：满足宪章 II（面向接口）；可用 fake egress 测试 Fail Closed、归因与并发，不绑定具体出口实现。
- **Alternatives considered**：
  - 入口直接依赖 `proxy-access`：与遗留实现耦合，且不利于替换。
  - 入口内置直连：违反 Fail Closed 与网关定位。

## 决策 4：Fail Closed

- **Decision**：出口连接/隧道建立失败时立即返回错误给客户端；不提供任何直连回退路径。Fail Closed 为默认且唯一行为。
- **Rationale**：满足 FR-008/SC-003 与隐私底线。
- **Alternatives considered**：
  - 可配置回退直连：会引入真实 IP 泄露风险，本期拒绝。

## 决策 5：状态与生命周期

- **Decision**：`GatewayEntry` 暴露 `start`/`status`/`stop`。状态包含监听地址、绑定出口标识、运行状态（Starting/Running/Stopped/Failed）。启动失败不进入 Running；停止后拒绝新连接。
- **Rationale**：满足 FR-005/FR-006/FR-007。
- **Alternatives considered**：
  - 仅后台进程无状态查询：不可验收。

## 决策 6：错误归因

- **Decision**：错误分类为 `Entry`（监听/协议/配置）、`Egress`（出口不可用/出口拒绝）、`Target`（经出口后目标不可达）。错误信息不含请求正文与凭据。
- **Rationale**：满足 FR-009/FR-011/SC-004。
- **Alternatives considered**：
  - 单一错误字符串：无法定位。

## 决策 7：并发与隔离

- **Decision**：每个入站连接独立任务处理；不共享可变请求上下文；共享状态仅限只读配置与受控状态字段。
- **Rationale**：满足 FR-010/SC-005。
- **Alternatives considered**：
  - 单线程串行：无法满足并发验收。

## 决策 8：测试策略

- **Decision**：
  - 单元测试：配置校验、状态迁移、错误映射。
  - 集成回归：本地 fake egress + 本地目标服务，验证 CONNECT 转发成功、path/query 不变、出口不可用 Fail Closed、并发 10 请求互不混淆、停止后不接受新连接。
  - 不依赖外网。
- **Rationale**：满足宪章 III/IV 与 SC-001~SC-005。
- **Alternatives considered**：
  - 仅真实外网测试：不可重复。
