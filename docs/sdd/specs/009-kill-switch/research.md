# 研究：Kill Switch（断连阻断）

## 决策 1：Kill Switch 范围

- **Decision**：本期 Kill Switch 约束代理入口/转发路径：出口隧道不可用或中断时阻断请求，不允许直连回退。
- **Rationale**：与当前代码能力一致；规格假设已限定不声称 OS 全局流量接管。
- **Alternatives considered**：
  - OS 防火墙/路由级全局阻断：超出当前仓库范围，需要系统级集成。

## 决策 2：默认策略

- **Decision**：采用默认安全（等效始终启用）。当前实现无直连路径，计划不引入“关闭 Kill Switch”的运行时开关。
- **Rationale**：满足 FR-005/SC-003，且避免增加危险配置面。
- **Alternatives considered**：
  - 增加可关闭配置：扩大误配置风险，本期不需要。

## 决策 3：行为表达

- **Decision**：隧道建立失败返回明确错误（现有 502/Bad Gateway 或等效明确错误），不尝试目标直连；并发失败互不影响其他会话的判定逻辑。
- **Rationale**：符合 FR-002/FR-003/FR-004/FR-007/FR-008。
- **Alternatives considered**：
  - 静默重试直连：违反 Kill Switch。

## 决策 4：验证方式

- **Decision**：新增 `kill_switch.rs` 测试：隧道失败被阻断、并发失败均被阻断、失败后隧道恢复可正常转发（证明阻断是策略而非死锁）。
- **Rationale**：覆盖 SC-001/SC-002/SC-004 的可验证部分。
- **Alternatives considered**：
  - 仅依赖既有 forwarding 测试：缺少 Kill Switch 契约命名与并发场景。
