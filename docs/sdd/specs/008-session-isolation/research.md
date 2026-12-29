# 研究：会话隔离

## 决策 1：会话边界定义

- **Decision**：本期“会话”定义为一次独立代理连接会话（从接受连接到连接关闭/失败的完整生命周期），对应一个独立连接上下文。
- **Rationale**：与现有 gateway-entry 实现和可测试边界一致；可直接验证不串线/不共享/可回收。
- **Alternatives considered**：
  - 浏览器级登录会话隔离：属于更高层（TI-008/应用层），超出本期。
  - 按 HTTP 请求（非连接）定义会话：与当前代理 CONNECT/流式转发模型不匹配。

## 决策 2：实现策略

- **Decision**：复用现有 per-connection 独立任务与局部缓冲，不引入共享会话状态；通过新增回归测试合同化行为，必要时仅做最小代码加固。
- **Rationale**：当前 `entry.rs` 已为每个 accept 创建独立 task 与独立 permit/stream；最小改动满足 FR-001~FR-007。
- **Alternatives considered**：
  - 引入全局会话表：增加共享状态与锁竞争，与隔离目标相悖。
  - 新增 session crate：当前行为边界在 gateway-entry 内，新增 crate 无实质收益。

## 决策 3：失败与容量

- **Decision**：会话内错误只返回当前会话错误响应；容量不足时返回明确 503（Fail Closed），不复用现有会话上下文。
- **Rationale**：符合 FR-004/FR-007 与现有 `max_connections` 行为。
- **Alternatives considered**：
  - 排队复用上下文：可能造成串扰/隐式状态耦合。

## 决策 4：验证方式

- **Decision**：新增 `session_isolation.rs`，覆盖并发双会话不同目标、失败会话不影响正常会话、会话结束后新会话可建立、容量不足拒绝。
- **Rationale**：直接映射 SC-001~SC-004。
- **Alternatives considered**：
  - 仅依赖已有 lifecycle/forwarding 测试：覆盖不够显式，缺少“会话隔离”契约命名。
