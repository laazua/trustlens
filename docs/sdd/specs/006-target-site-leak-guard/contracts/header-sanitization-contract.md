# 契约：HTTP 请求头净化（目标站点信息泄露防护）

## 目标

定义 gateway-entry 转发 HTTP 代理请求时的请求头净化行为。

## 契约要求

- **C-001（剥离泄露头）**：`X-Forwarded-For`、`X-Real-IP`、`Forwarded`、`Via`、`Client-IP`、`True-Client-IP`、`X-Forwarded-Host`、`X-Forwarded-Proto`、`X-Forwarded-Port` 不得转发到目标站点。
- **C-002（剥离代理控制头）**：`Proxy-Authorization`、`Proxy-Connection` 不得转发到目标站点。
- **C-003（大小写不敏感）**：剥离匹配对头名大小写不敏感，且覆盖重复头。
- **C-004（保留业务头）**：非剥离清单业务头与 body 原样保留。
- **C-005（Host 保证）**：缺少 `Host` 时补充正确目标 host。
- **C-006（CONNECT 不注入）**：CONNECT 响应/隧道不注入身份信息，不改写隧道字节。

## 验证契约

- 目标站点捕获到的请求不包含 C-001/C-002 头。
- 目标站点捕获到业务头与 body 与客户端发送一致（除必要的 Host 补充）。
- CONNECT 场景数据透传成功，无额外注入。
