# 契约：会话隔离（Session Isolation）

## 目标

定义代理连接会话的隔离边界，确保会话间无连接上下文共享、无响应串线、失败不扩散。

## 契约要求

- **C-001（独立上下文）**：每个会话 MUST 拥有独立 `SessionContext.client_stream`、`SessionContext.request_buffer`、`SessionContext.route_result`、`SessionContext.upstream_tunnel`。
- **C-002（无跨会话复用）**：会话结束后不得复用旧上下文；新会话必须获得新上下文。
- **C-003（失败隔离）**：一个会话失败仅影响该会话，其他会话可继续完成。
- **C-004（并发无串线）**：并发会话响应必须与请求会话一一对应。
- **C-005（容量 Fail Closed）**：当 `SessionAdmission.admitted=false`（超并发上限）时明确拒绝，不复用已有会话上下文。
- **C-006（无敏感泄露）**：会话错误不包含凭据。

## 验证契约

- 两个并发会话访问不同目标，响应内容互不串线。
- 一个会话上游失败返回错误，另一个会话成功。
- 会话关闭后再发起新会话可成功。
- 超过并发上限的新会话被明确拒绝。
