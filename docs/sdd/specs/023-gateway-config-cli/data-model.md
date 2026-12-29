# 数据模型：网关配置文件与 CLI 启动入口

## 实体：GatewayConfig（网关配置）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `listen_addr` | String，非空 | 监听地址 |
| `egresses` | Vec<EgressConfig>，非空 | 出口列表 |
| `policy` | PolicyConfig | 默认路由策略 |

## 实体：EgressConfig

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `id` | String，非空 | 出口 id |
| `kind` | String（`http_proxy`） | 出口类型 |
| `endpoint` | String，非空 | 出口端点 |
| `enabled` | bool，默认 true | 是否启用 |

## 实体：PolicyConfig

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `default_egress_binding_id` | Option<String> | 默认出口 id |
