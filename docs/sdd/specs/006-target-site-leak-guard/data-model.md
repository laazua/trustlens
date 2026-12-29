# 数据模型：目标站点信息泄露防护

## 实体：HeaderSanitizationPolicy（请求头净化策略）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `stripped_headers` | 固定清单（大小写不敏感） | 必须移除的头名集合 |
| `preserve_unknown` | bool，固定为 `true` | 未知头默认保留 |

**默认剥离清单**：
- 身份泄露类：`x-forwarded-for`、`x-real-ip`、`forwarded`、`via`、`client-ip`、`true-client-ip`、`x-forwarded-host`、`x-forwarded-proto`、`x-forwarded-port`
- 代理控制类：`proxy-authorization`、`proxy-connection`

## 实体：SanitizedRequest（净化后请求）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `method` | String，保持原值 | 请求方法 |
| `path` | String，保持原值 | 请求路径 |
| `version` | String，保持原值/默认 HTTP/1.1 | 协议版本 |
| `headers` | 键值列表，不含剥离清单头 | 出站请求头 |
| `body` | bytes，保持原值 | 请求体 |

**校验规则**：
- 任一剥离清单头（任意大小写、重复出现）不得出现在 `headers`。
- 非剥离清单业务头必须保留。
- `Host` 缺失时必须补充目标 host。

## 状态转换

```text
原始 HTTP 代理请求
  -> 解析请求行/头/body
  -> 移除剥离清单头（大小写不敏感）
  -> 保留业务头
  -> 确保 Host 存在
  -> 转发净化后请求
```
