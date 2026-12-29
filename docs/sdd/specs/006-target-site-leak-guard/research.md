# 研究：目标站点信息泄露防护

## 决策 1：在 `proxy.rs` 内实现最小净化

- **Decision**：在 HTTP 转发构造出站请求头时，统一按黑名单剥离敏感头。
- **Rationale**：现有代码已在 `handle_http` 重建请求头；扩展一处即可覆盖。
- **Alternatives considered**：
  - 新增独立 crate：当前仅一处使用，过度拆分。
  - 在 CONNECT 中解析 TLS：不可行且超范围。

## 决策 2：默认保留 + 明确剥离清单

- **Decision**：默认保留未知头；仅剥离明确泄露/代理控制头。
- **Rationale**：兼容性风险最低，满足 FR-004/FR-008。
- **Alternatives considered**：
  - 白名单模式：易破坏业务请求。
  - 黑名单但仅少量头：覆盖不足。

## 决策 3：剥离清单（MVP）

- **Decision**：剥离 `x-forwarded-for`、`x-real-ip`、`forwarded`、`via`、`client-ip`、`true-client-ip`、`x-forwarded-host`、`x-forwarded-proto`、`x-forwarded-port`、`proxy-authorization`、`proxy-connection`。
- **Rationale**：覆盖常见真实 IP/链路泄露与代理凭据泄露；大小写不敏感匹配。
- **Alternatives considered**：
  - 仅剥离 X-Forwarded-For：遗漏常见变体。
  - 剥离 User-Agent/Cookie：会破坏业务或改变语义，超出本期。

## 决策 4：CONNECT 不注入

- **Decision**：CONNECT 继续仅返回 `200 Connection Established` 并透传字节，不新增头。
- **Rationale**：隧道内为加密流量；网关不应也无法安全改写。
- **Alternatives considered**：
  - MITM 解密：违反范围与安全边界。

## 决策 5：验证方式

- **Decision**：用本地 MockHttpTarget 捕获收到的原始请求头，断言敏感头不存在、业务头存在。
- **Rationale**：直接验证目标站点视角，贴合 SC-001~SC-003。
- **Alternatives considered**：
  - 仅单元测试函数：缺少端到端转发路径证据。
