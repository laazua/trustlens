# 研究：应用流量隔离

## 决策 1：应用归属的确定方式

- **Decision**：应用归属由“接入的应用隔离通道监听地址”确定。每个 `ApplicationIsolationChannelConfig` 拥有独立 `listen_addr`，连接该地址的流量即属于该通道。
- **Rationale**：当前网关是本地代理入口模型；按监听地址区分通道最小、可测试、无歧义，满足“接入层明确通道选择机制”的规格假设。
- **Alternatives considered**：
  - 在请求头中携带应用 ID：需要额外协议约定且易伪造/误配，MVP 不采用。
  - 按源进程识别：依赖 OS 能力，超出本期范围。

## 决策 2：隔离边界的实现单元

- **Decision**：每个通道独立创建 `GatewayEntry` 实例与独立 connector 映射（`HashMap<String, C>`），由 `AppIsolationManager` 持有。
- **Rationale**：复用已验证的 `gateway-entry` 路由/Fail Closed 行为；独立实例天然隔离监听器、状态、connector 映射与连接处理上下文。
- **Alternatives considered**：
  - 单监听器内按规则分流：增加归属判断复杂度，且更易出现共享状态。
  - 新建独立代理实现：重复已有能力，违反最小改动。

## 决策 3：同一出口定义复用策略

- **Decision**：配置层允许不同通道引用相同出口定义值，但每个通道运行时持有独立 connector 实例/映射；不得共享运行时连接上下文对象。
- **Rationale**：满足规格边界情况（允许配置层复用同一出口定义），同时保证运行时隔离。
- **Alternatives considered**：
  - 全局禁止相同出口定义：过度限制，非规格要求。

## 决策 4：失败处理

- **Decision**：配置校验失败、通道重复/缺失/监听冲突、通道启动失败、通道出口不可用均 Fail Closed；错误包含通道标识，不包含凭据。
- **Rationale**：符合 FR-007/FR-008/FR-010 与宪章安全约束。
- **Alternatives considered**：
  - 回退到其他通道或直连：会造成跨通道泄漏，禁止。

## 决策 5：范围边界

- **Decision**：仅实现应用通道配置模型、校验、按通道隔离运行与回归测试；不实现 OS 网络命名空间、进程级透明代理、动态热更新。
- **Rationale**：对齐规格“最小可交付能力”与当前仓库形态。
- **Alternatives considered**：
  - 引入 Linux Network Namespace：超出当前代码库与测试环境范围。
