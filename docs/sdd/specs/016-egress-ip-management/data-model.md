# 数据模型：出口 IP 管理

## 实体：NodeRecord（出口节点记录）

| 字段 | 类型/约束 | 说明 |
|------|-----------|------|
| `id` | String，非空，唯一 | 节点标识 |
| `endpoint` | String，非空 | 节点端点信息 |
| `egress_ip` | String，非空，合法 IP | 出口 IP（受校验） |
| `status` | NodeStatus | 管理状态 |

## 实体：NodeStatus（节点状态）

| 值 | 说明 |
|----|------|
| `Enabled` | 可参与后续选择 |
| `Disabled` | 停用，保留记录 |

## 实体：EgressNodeRegistry（节点注册表）

| 方法 | 说明 |
|------|------|
| `register(record)` | 校验并登记；重复/非法 Fail Closed |
| `get(id)` | 按标识查询，不存在返回明确错误 |
| `list()` | 返回全部记录 |
| `set_status(id, status)` | 更新状态；不存在 Fail Closed |
