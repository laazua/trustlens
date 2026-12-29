# 契约：Kill Switch（断连阻断）

## 目标

定义隧道不可用时的安全阻断行为，确保无非授权直连回退。

## 契约要求

- **C-001（默认安全）**：`KillSwitchPolicy.enabled` 默认安全（等效 true）；`KillSwitchPolicy.fallback_direct` 必须为 false。
- **C-002（隧道不可用阻断）**：当 `TunnelAvailabilityState.state` 为 `unavailable/interrupted` 时，请求必须被阻断。
- **C-003（禁止直连回退）**：任何失败路径不得直接连接目标；`BlockedRequest.direct_fallback_attempted` 必须为 false。
- **C-004（会话隔离）**：一个会话被阻断不影响其他会话的独立判定。
- **C-005（可定位错误）**：阻断错误明确且不含敏感凭据。
- **C-006（恢复可用）**：隧道恢复可用后，新会话可正常通过隧道转发。

## 验证契约

- 隧道建立失败时返回明确错误，目标侧无直连命中。
- 并发失败会话全部被阻断。
- 恢复后请求成功。
