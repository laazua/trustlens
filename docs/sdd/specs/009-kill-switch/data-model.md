# 数据模型：Kill Switch（断连阻断）

## 实体：KillSwitchPolicy（断连阻断策略）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `enabled` | bool，默认安全（等效 true） | 隧道不可用时是否阻断非授权直连 |
| `fallback_direct` | bool，固定为 false | 是否允许直连回退（本期禁止） |

**规则**：
- 默认安全；系统不得在隧道不可用时走 `fallback_direct=true` 路径。

## 实体：TunnelAvailabilityState（隧道可用状态）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `state` | `available/unavailable/interrupted` | 隧道可用性 |
| `reason` | Option<String> | 不可用原因（不含凭据） |

## 实体：BlockedRequest（被阻断请求）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `session_scope` | 连接会话 | 被阻断的会话 |
| `reason` | String | 阻断原因（不含凭据） |
| `direct_fallback_attempted` | bool，必须为 false | 是否尝试直连回退 |

**规则**：
- 当 `TunnelAvailabilityState.state!=available` 且 Kill Switch 启用时，请求必须被阻断。
- `BlockedRequest.direct_fallback_attempted` 必须始终为 `false`。
