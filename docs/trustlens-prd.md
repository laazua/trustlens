# trustLens 产品需求清单（PRD）

> 来源：ChatGPT 分享链接 https://chatgpt.com/share/6b320232-80b0-83e9-a299-538d4e6f11c6（已整理为项目文档）


trustLens 的定位可以定义为：

**一个以网络身份隔离、流量隐私保护和安全出口管理为核心的 Privacy Protection Gateway。**

它不是简单的 VPN，也不是单纯的代理服务器，而是一个位于用户设备与互联网之间的隐私控制层。

它的核心目标是：

1. **身份解耦（Identity Decoupling）**：降低真实身份、网络身份、账号身份之间的关联。
2. **流量隔离（Traffic Isolation）**：不同用户、应用、会话之间的网络流量相互隔离。
3. **加密传输（Encrypted Transport）**：保护传输过程中的数据机密性和完整性。
4. **出口管理（Egress Management）**：控制网络出口、出口 IP 和路由策略。
5. **数据最小化（Data Minimization）**：减少日志、元数据和可识别信息的收集。
6. **隐私审计（Privacy Auditing）**：让用户知道哪些信息可能被暴露，以及隐私保护是否生效。

建议将 trustLens 拆分为 10 个核心子系统，逐步实现，而不是一开始就开发成一个功能庞大的网络代理平台。

## 一、整体系统架构

      **用户设备 / 应用**
    Browser · Desktop · Mobile · CLI · API
        <icon name="arrow-down" color="secondary" size="lg"/>
        **① TrustLens Client Agent**
    设备接入、身份认证、策略同步、流量接管
        <icon name="arrow-down" color="secondary" size="lg"/>
        **② Privacy Protection Gateway**
          {#each [{a:"流量隔离",b:"Traffic Isolation"},{a:"身份解耦",b:"Identity Decoupling"},{a:"加密传输",b:"Encryption"},{a:"出口管理",b:"Egress Control"},{a:"DNS 隐私",b:"DNS Privacy"},{a:"数据最小化",b:"Data Minimization"},{a:"访问控制",b:"Access Control"},{a:"隐私审计",b:"Privacy Audit"}] as item}
                              **{item.a}**
            {item.b}
                        {/each}
            <icon name="arrow-down" color="secondary" size="lg"/>
        **③ Egress Network Layer**
    多出口路由 · 代理节点 · NAT · 防泄漏 · 故障切换
        <icon name="arrow-down" color="secondary" size="lg"/>
        **Internet / External Services**
    Web · API · SaaS · Public Internet
  
控制平面（Control Plane）负责身份、策略、配置、审计和管理；数据平面（Data Plane）负责真实流量转发、隔离、加密和出口控制。两者应当分离，避免管理服务故障影响已经建立的流量安全边界。

---

## 二、核心功能需求清单

以下按照产品需求编号组织，可以直接作为研发团队的需求池（Product Backlog）。

### 1. 流量隔离模块（Traffic Isolation）

**P0 核心模块**

目标：确保不同用户、应用、网络会话之间的流量不会意外混合或共享身份上下文。

| 编号 | 功能需求 | 具体要求 |
|---|---|---|
| TI-001 | 用户流量隔离 | 不同用户使用独立流量上下文 |
| TI-002 | 应用流量隔离 | 不同应用可以使用独立网络通道 |
| TI-003 | 会话隔离 | 不同会话使用独立连接上下文 |
| TI-004 | 网络命名空间 | 支持 Linux Network Namespace |
| TI-005 | 路由隔离 | 不同隔离域使用独立路由表 |
| TI-006 | 连接池隔离 | 禁止跨隔离域复用连接 |
| TI-007 | DNS 隔离 | 不同隔离域使用独立 DNS 上下文 |
| TI-008 | Cookie 隔离 | 支持浏览器会话隔离策略 |
| TI-009 | 临时会话 | 支持会话销毁及临时环境 |
| TI-010 | 隔离状态检查 | 检测流量是否发生跨域泄漏 |

**关键设计要求：**

- 每个 Isolation Domain 拥有独立的网络上下文。
- 每个 Domain 拥有独立的 DNS 配置。
- 不同 Domain 不共享连接池。
- 隔离策略应当默认拒绝未授权的跨域通信。
- 隔离域销毁后，应清理其临时状态、连接和密钥。

建议引入一个核心概念：

`Isolation Domain`

例如：

```text
trustLens
 ├── Domain-A
 │    ├── Application-A
 │    ├── Session-A1
 │    └── Egress-A
 │
 ├── Domain-B
 │    ├── Application-B
 │    ├── Session-B1
 │    └── Egress-B
 │
 └── Domain-C
      ├── Application-C
      └── Egress-C
```

Domain 是 trustLens 最重要的隔离边界。

### 2. 身份解耦模块（Identity Decoupling）

**P0 核心模块**

目标：将用户真实身份、trustLens 内部身份、网络出口身份和外部应用身份分离。

| 编号 | 功能需求 | 具体要求 |
|---|---|---|
| ID-001 | 内部匿名标识 | 为用户生成随机内部标识 |
| ID-002 | 身份映射隔离 | 真实身份与内部标识分开存储 |
| ID-003 | 域级身份 | 每个 Isolation Domain 使用独立身份标识 |
| ID-004 | 会话身份 | 每个会话可生成独立标识 |
| ID-005 | 凭据隔离 | 不同域的凭据独立管理 |
| ID-006 | Token 管理 | 支持短生命周期访问 Token |
| ID-007 | 凭据加密 | 使用安全密钥管理机制保护凭据 |
| ID-008 | 身份关联控制 | 限制不同域之间的身份信息传递 |
| ID-009 | 元数据最小化 | 减少对外暴露的用户元数据 |
| ID-010 | 身份生命周期 | 支持创建、轮换、撤销和销毁 |

需要特别区分三个概念：

| 身份类型 | 示例 | 管理方式 |
|---|---|---|
| 真实身份 | 用户账户、邮箱 | 尽量不进入数据平面 |
| 内部身份 | UUID、随机主体标识 | trustLens 内部使用 |
| 出口身份 | 出口 IP、网络节点 | 由出口策略控制 |

注意：身份解耦不等于自动匿名。浏览器指纹、账号登录、行为模式和第三方追踪仍然可能建立关联。产品应明确披露这些边界。

### 3. 加密传输模块（Encrypted Transport）

**P0 核心模块**

目标：保护用户设备到网关、网关到出口节点之间的网络传输安全。

| 编号 | 功能需求 | 具体要求 |
|---|---|---|
| EN-001 | 客户端加密隧道 | 支持安全加密隧道 |
| EN-002 | 节点间加密 | 网关与出口节点之间加密 |
| EN-003 | 传输完整性 | 防止数据在传输过程中被篡改 |
| EN-004 | 密钥管理 | 支持密钥生成、存储、轮换 |
| EN-005 | 证书管理 | 支持证书签发、验证和吊销 |
| EN-006 | 前向安全性 | 支持 Forward Secrecy |
| EN-007 | 加密套件 | 使用现代安全密码套件 |
| EN-008 | DNS 加密 | 支持 DoH / DoT |
| EN-009 | 隧道重连 | 网络变化后自动恢复连接 |
| EN-010 | 证书校验 | 严格验证远端节点身份 |

建议的技术选型：

| 技术 | 应用场景 |
|---|---|
| WireGuard | 设备到网关的加密隧道 |
| TLS 1.3 | API、控制平面及服务间通信 |
| mTLS | 内部服务身份认证 |
| DoH / DoT | DNS 请求保护 |
| X25519 | 密钥交换 |
| ChaCha20-Poly1305 / AES-GCM | 数据加密和认证 |

特别注意：trustLens 不应将 HTTPS 流量默认解密。TLS 终止或 HTTPS 中间人检查需要单独的明确授权和独立的安全设计。

### 4. 出口管理模块（Egress Management）

**P0 核心模块**

目标：统一控制用户流量从哪里出去、通过什么节点出去，以及出口异常时如何处理。

| 编号 | 功能需求 | 具体要求 |
|---|---|---|
| EG-001 | 多出口支持 | 支持配置多个网络出口 |
| EG-002 | 出口 IP 管理 | 管理出口 IP 和节点信息 |
| EG-003 | 出口策略 | 支持按 Domain 绑定出口 |
| EG-004 | 出口选择 | 支持手动及策略化选择 |
| EG-005 | 出口轮换 | 按策略进行出口切换 |
| EG-006 | 出口健康检查 | 检测节点延迟、可用性 |
| EG-007 | 故障切换 | 出口异常时执行安全切换 |
| EG-008 | Kill Switch | 隧道断开时阻断非授权直连 |
| EG-009 | 地理位置策略 | 按国家、区域选择出口 |
| EG-010 | 出口白名单 | 限制允许访问的目标网络 |
| EG-011 | 出口负载均衡 | 支持多节点流量分配 |
| EG-012 | 出口审计 | 记录策略执行结果 |

出口策略建议支持：

```yaml
domain: domain-a

egress:
  mode: dedicated
  node: egress-us-01
  fallback: deny
  dns: dedicated
  kill_switch: true

routing:
  ipv4: tunnel_only
  ipv6: tunnel_only
  direct_access: deny
```

这里有一个重要设计原则：

**出口故障时默认 Fail Closed，而不是自动回落到用户本地网络。**

否则可能出现保护隧道断开、真实公网 IP 暴露的问题。

### 5. DNS 隐私保护模块（DNS Privacy）

**P0 核心模块**

DNS 是容易被忽略的隐私泄漏渠道，需要单独设计。

| 编号 | 功能需求 | 具体要求 |
|---|---|---|
| DNS-001 | DNS 请求接管 | 接管受保护域的 DNS 请求 |
| DNS-002 | DNS 加密 | 支持 DoH / DoT |
| DNS-003 | DNS 出口绑定 | DNS 与对应流量使用一致的出口策略 |
| DNS-004 | DNS 缓存隔离 | 不同 Domain 独立缓存 |
| DNS-005 | DNS 泄漏检测 | 检测是否绕过网关 |
| DNS-006 | DNS 污染检测 | 检测异常解析结果 |
| DNS-007 | DNS 策略管理 | 支持允许、阻止和自定义解析策略 |
| DNS-008 | DNS 日志控制 | 支持关闭或最小化 DNS 日志 |
| DNS-009 | IPv6 DNS 管理 | 防止 IPv6 DNS 旁路 |
| DNS-010 | 域名访问控制 | 支持域名级访问策略 |

### 6. 数据最小化模块（Data Minimization）

**P0 核心模块**

这是 trustLens 与普通 VPN、代理工具形成差异化的关键。

| 编号 | 功能需求 | 具体要求 |
|---|---|---|
| DM-001 | 无内容日志 | 默认不记录用户通信内容 |
| DM-002 | 日志最小化 | 仅收集运行必要的元数据 |
| DM-003 | 日志生命周期 | 支持自动过期和删除 |
| DM-004 | 日志匿名化 | 降低日志与真实用户的关联 |
| DM-005 | 敏感数据脱敏 | 对 IP、Token 等进行脱敏 |
| DM-006 | 临时会话 | 支持不持久化会话状态 |
| DM-007 | 配置加密 | 敏感配置加密保存 |
| DM-008 | 密钥隔离 | 用户密钥与业务数据库分离 |
| DM-009 | 数据删除 | 支持用户主动删除相关数据 |
| DM-010 | 数据采集透明度 | 明确展示采集的数据类型和用途 |

建议建立明确的数据分类：

| 数据类型 | 默认策略 |
|---|---|
| 用户通信内容 | 不采集 |
| DNS 查询内容 | 不持久化 |
| 访问目标域名 | 默认不持久化 |
| 用户真实 IP | 尽量不存储，必要时短暂处理 |
| 内部随机标识 | 允许必要的短期使用 |
| 出口运行指标 | 可采集聚合数据 |
| 安全事件 | 最小化记录，设置保留期限 |
| 管理操作日志 | 保留必要的审计记录 |

需要强调：不记录内容日志，不代表不存在网络元数据。网关运营方、上游网络服务商以及目的网站仍可能观察到不同层面的连接信息。

### 7. 隐私防泄漏模块（Privacy Leak Prevention）

**P0 核心模块**

这是一个横向安全模块，应覆盖整个数据平面。

| 编号 | 功能需求 | 具体要求 |
|---|---|---|
| LP-001 | IPv4 泄漏检测 | 检查是否存在本地直连 |
| LP-002 | IPv6 泄漏检测 | 检查 IPv6 旁路 |
| LP-003 | DNS 泄漏检测 | 检查 DNS 是否绕过保护 |
| LP-004 | WebRTC 风险检测 | 检查浏览器网络地址暴露风险 |
| LP-005 | 隧道断开保护 | 断开后阻断非授权流量 |
| LP-006 | 路由变更检测 | 监测默认路由变化 |
| LP-007 | 接口变化检测 | 监测 Wi-Fi、移动网络切换 |
| LP-008 | 配置完整性 | 检查保护策略是否被篡改 |
| LP-009 | 防火墙规则校验 | 确保规则持续生效 |
| LP-010 | 泄漏告警 | 发现异常时及时告警 |

建议将隐私泄漏分为四种状态：

- Protected：保护策略生效。
- Degraded：部分保护能力下降。
- Exposed：检测到隐私泄漏。
- Unknown：无法确认保护状态。

不能仅凭隧道已连接就显示 Protected。

### 8. 访问控制与策略引擎（Policy Engine）

**P1 重要模块**

目标：让用户通过统一策略控制网络行为。

| 编号 | 功能需求 | 具体要求 |
|---|---|---|
| PE-001 | 策略管理 | 创建、修改、删除策略 |
| PE-002 | 用户策略 | 按用户设置规则 |
| PE-003 | 应用策略 | 按应用设置规则 |
| PE-004 | 域隔离策略 | 按 Isolation Domain 设置规则 |
| PE-005 | 目标策略 | 按 IP、域名、端口控制 |
| PE-006 | 出口策略 | 指定允许使用的出口 |
| PE-007 | 默认拒绝 | 未匹配规则默认拒绝或按明确配置处理 |
| PE-008 | 策略优先级 | 支持规则优先级 |
| PE-009 | 策略版本 | 支持版本管理和回滚 |
| PE-010 | 策略热更新 | 更新规则时尽量不影响现有连接 |

建议使用统一策略模型：

```yaml
policy:
  id: policy-001
  domain: domain-a

  network:
    default_action: deny

  dns:
    encrypted: true
    dedicated: true

  egress:
    mode: dedicated
    kill_switch: true

  privacy:
    content_logging: false
    metadata_logging: minimal

  isolation:
    cross_domain: deny
```

### 9. 管理控制台（Management Console）

**P1 重要模块**

目标：让用户能够理解和管理整个隐私保护网关。

| 编号 | 功能需求 | 具体要求 |
|---|---|---|
| MC-001 | 用户管理 | 创建和管理用户 |
| MC-002 | 设备管理 | 查看、注册和撤销设备 |
| MC-003 | Domain 管理 | 创建和销毁隔离域 |
| MC-004 | 节点管理 | 管理网关和出口节点 |
| MC-005 | 策略管理 | 管理网络和隐私策略 |
| MC-006 | 连接状态 | 查看实时连接状态 |
| MC-007 | 出口状态 | 查看当前出口及健康情况 |
| MC-008 | 隐私状态 | 展示隐私保护状态 |
| MC-009 | 流量统计 | 展示上下行流量 |
| MC-010 | 告警管理 | 展示泄漏及异常事件 |
| MC-011 | 配置备份 | 备份和恢复配置 |
| MC-012 | 权限管理 | 支持管理员和普通用户角色 |

建议控制台重点展示：

  <row align="center" justify="between">
    **trustLens Dashboard**
    **Protected**
  </row>
                    隔离域
        <title size="2xl" tabularNums>03</title>
        Active Domains
                            出口节点
        <title size="2xl" tabularNums>05</title>
        Available Nodes
                            加密隧道
        <title size="2xl">Active</title>
        Tunnel Status
                            DNS 保护
        <title size="2xl">Enabled</title>
        DNS Protection
              **隐私保护检查**
  {#each [{name:"流量隔离",state:"正常"},{name:"加密传输",state:"正常"},{name:"DNS 防泄漏",state:"正常"},{name:"IPv6 防泄漏",state:"正常"},{name:"Kill Switch",state:"正常"}] as item}
    <row align="center" justify="between">
      {item.name}
      <row align="center" gap={1}>
        <icon name="check-circle-filled" color="success" size="sm"/>
        {item.state}
      </row>
    </row>
  {/each}
  <caption color="secondary">示意数据，仅用于产品界面设计，不代表真实检测结果。</caption>

### 10. 隐私审计与安全验证（Privacy Audit）

**P1 重要模块**

| 编号 | 功能需求 | 具体要求 |
|---|---|---|
| PA-001 | 隔离审计 | 验证不同 Domain 的隔离情况 |
| PA-002 | 出口审计 | 验证流量出口是否符合策略 |
| PA-003 | DNS 审计 | 验证 DNS 路由和泄漏情况 |
| PA-004 | 加密审计 | 检查传输加密状态 |
| PA-005 | 日志审计 | 检查是否收集了非必要数据 |
| PA-006 | 配置审计 | 检查安全配置是否符合要求 |
| PA-007 | 安全事件 | 记录策略违反及异常事件 |
| PA-008 | 隐私报告 | 生成隐私保护报告 |
| PA-009 | 自动化测试 | 定期执行防泄漏测试 |
| PA-010 | 审计导出 | 支持导出审计结果 |

---

## 三、基础设施与运维需求

除了上面十个业务模块，还需要建设底层运行基础设施。

| 模块 | 功能需求 |
|---|---|
| Gateway Runtime | 网关进程生命周期管理 |
| Network Stack | 网络接口、路由、NAT 管理 |
| Firewall | nftables / eBPF 防火墙 |
| Traffic Engine | 数据包转发和流量处理 |
| Node Manager | 网关节点注册与管理 |
| Config Manager | 配置分发、校验、版本控制 |
| Secret Manager | 密钥和敏感凭据管理 |
| Health Monitor | 节点健康监控 |
| Metrics | CPU、内存、带宽、延迟指标 |
| Alerting | 故障和安全事件告警 |
| Update Manager | 安全更新和版本回滚 |
| Backup & Recovery | 配置备份及灾难恢复 |

## 四、非功能性需求（NFR）

这部分非常重要，因为网络网关不是普通 Web 应用。即使功能全部实现，性能、可靠性和安全性不达标，也不能投入生产。

建议设置以下初始目标，最终根据实际部署规模压测调整。

| 类别 | 需求 | 初始验收目标 |
|---|---|---|
| 性能 | 网关转发吞吐量 | 单节点目标 1Gbps |
| 性能 | 网关额外延迟 | P95 小于 10ms（不含公网路径） |
| 性能 | 并发连接 | 单节点支持 10 万连接，压测验证 |
| 可用性 | 网关可用性 | 目标 99.9% |
| 安全 | 加密 | 默认 TLS 1.3 / WireGuard |
| 安全 | 管理接口 | 强身份认证、权限控制 |
| 安全 | 密钥 | 不明文持久化 |
| 隐私 | 通信内容日志 | 默认关闭 |
| 隐私 | 元数据收集 | 最小化 |
| 可靠性 | 网络断开 | 默认 Fail Closed |
| 兼容性 | Linux | Ubuntu / Debian 等主流发行版 |
| 可观测性 | 指标 | 提供性能和安全状态指标 |
| 可维护性 | 配置管理 | 可验证、可回滚 |
| 可扩展性 | 节点部署 | 支持水平扩展 |

另外，需要明确两个容易混淆的指标：

- 99.9% 是目标可用性，不是已经实现的保证。
- 1Gbps 是建议的单节点测试目标，不代表所有加密、隔离和过滤功能开启后都能达到。

---

## 五、建议的技术架构与技术选型

如果 trustLens 采用 Linux 作为第一阶段运行平台，我建议使用相对成熟的网络技术构建，而不是从零开发网络协议栈。

| 层次 | 推荐技术 | 用途 |
|---|---|---|
| 客户端 | Go / Rust | Agent、隧道管理 |
| 控制平面 | Go | API、策略管理、节点管理 |
| 数据平面 | Linux Kernel | 网络转发 |
| 隧道 | WireGuard | 加密隧道 |
| 流量处理 | nftables / eBPF | 流量控制、隔离 |
| 网络隔离 | Network Namespace | 隔离域 |
| DNS | Unbound / CoreDNS | DNS 解析和策略 |
| 数据库 | PostgreSQL | 配置和管理数据 |
| 缓存 | Redis | 临时状态和任务 |
| 密钥管理 | Vault / KMS | 密钥生命周期 |
| 管理后台 | React / TypeScript | Web 控制台 |
| 监控 | Prometheus / Grafana | 性能和运行监控 |
| 日志 | Loki | 最小化运行日志 |

推荐采用以下部署结构：

  **Control Plane**
                    API Server
                            Policy Engine
                            Identity Manager
                            Node Manager
              <divider color="subtle"/>
  **Data Plane**
                    WireGuard
                            nftables / eBPF
                            Namespace Manager
                            Egress Router
              <divider color="subtle"/>
  **Infrastructure**
            PostgreSQL              Vault / KMS              Prometheus              Grafana      
一个重要的架构原则：控制平面不应该参与每一个数据包的转发。数据平面应独立运行，即使控制平面暂时不可用，也要维持已经下发的安全策略。

## 六、MVP 版本需求：第一阶段应该实现什么？

不建议一开始实现全部功能。

trustLens 最重要的是先证明三件事：

1. 不同网络身份能够隔离。
2. 所有受保护流量能够经过指定出口。
3. 隧道、DNS 或出口发生异常时，不会意外泄漏真实网络连接。

我建议分为三个版本。

  <row align="center" justify="between">
    **V0.1 — Core Gateway**
    **第一优先级**
  </row>
  目标：建立可工作的隐私保护网关
  {@body const mvp1 = ["Linux Gateway 基础环境","WireGuard 加密隧道","Network Namespace 隔离","独立 DNS 上下文","多出口路由管理","IPv4 / IPv6 防泄漏","Kill Switch","基础策略引擎","网关健康检测","流量转发测试"]}
  {@body const [done1,setDone1] = DIL.useState([])}
  <row align="center" justify="between">
    实施进度
    <title size="lg" color="success" tabularNums>{done1.length}/{mvp1.length}</title>
  </row>
          {#each mvp1 as item}
    <checkbox key={item} checked={done1.includes(item)} onChange={v=>setDone1(old=>v?[...old,item]:old.filter(x=>x!==item))}>{item}</checkbox>
  {/each}
  <divider color="subtle"/>
  <row align="center" justify="between">
    **V0.2 — Privacy Management**
    **第二优先级**
  </row>
  目标：建立可管理、可配置的隐私系统
  {@body const mvp2 = ["Identity Decoupling","Domain 独立身份标识","出口节点动态管理","策略管理后台","设备管理","临时会话","日志最小化","密钥轮换","隐私状态 Dashboard","自动化泄漏检测"]}
  {@body const [done2,setDone2] = DIL.useState([])}
  {done2.length}/{mvp2.length} 项完成
  {#each mvp2 as item}
    <checkbox key={item} checked={done2.includes(item)} onChange={v=>setDone2(old=>v?[...old,item]:old.filter(x=>x!==item))}>{item}</checkbox>
  {/each}
  <divider color="subtle"/>
  <row align="center" justify="between">
    **V1.0 — Production Gateway**
    **第三优先级**
  </row>
  目标：具备生产环境运行能力
  {@body const mvp3 = ["多节点高可用","出口自动故障切换","分布式策略管理","RBAC 权限管理","安全审计报告","自动化安全测试","灾难恢复","配置备份和回滚","性能优化","部署及升级管理"]}
  {@body const [done3,setDone3] = DIL.useState([])}
  {done3.length}/{mvp3.length} 项完成
  {#each mvp3 as item}
    <checkbox key={item} checked={done3.includes(item)} onChange={v=>setDone3(old=>v?[...old,item]:old.filter(x=>x!==item))}>{item}</checkbox>
  {/each}

## 七、必须定义的验收测试（Acceptance Criteria）

建议将以下测试作为 trustLens 的核心质量门槛。

| 测试编号 | 测试场景 | 通过条件 |
|---|---|---|
| AT-001 | Domain A 和 B 同时运行 | 两者网络上下文互相隔离 |
| AT-002 | Domain A 访问公网 | 使用指定出口 |
| AT-003 | Domain A 隧道断开 | 不允许通过本地网络直连 |
| AT-004 | IPv6 环境访问 | 不出现未经授权的 IPv6 旁路 |
| AT-005 | DNS 请求测试 | DNS 使用指定加密解析路径 |
| AT-006 | 出口节点故障 | 按策略安全切换或阻断 |
| AT-007 | 会话销毁 | 临时会话状态按策略清理 |
| AT-008 | 密钥轮换 | 旧密钥按预定策略失效 |
| AT-009 | 日志检查 | 不存在未经授权的敏感数据采集 |
| AT-010 | 控制平面故障 | 数据平面继续执行最后一份有效安全策略 |

还需要增加一个非常关键的测试：

**AT-011：身份关联风险测试**

验证不同 Isolation Domain 是否因为以下因素产生意外关联：

- 相同出口 IP。
- 共享 DNS 缓存。
- 共享 TLS 或 HTTP 连接。
- 共享 Cookie 或浏览器存储。
- 相同内部标识或会话 Token。
- 相同的可识别日志元数据。

需要注意，相同出口 IP 并不必然代表隔离失效，但它会成为不同活动之间的一个关联信号。

## 八、trustLens 需要明确的产品边界

这是产品设计阶段必须解决的问题。

| 隐私风险 | trustLens 能否解决 | 说明 |
|---|---|---|
| 真实公网 IP 暴露 | 可以显著降低 | 依赖隧道及防泄漏机制 |
| DNS 请求泄漏 | 可以显著降低 | 需要 DNS 接管 |
| 不同应用网络混用 | 可以降低 | 依赖隔离机制 |
| 真实身份与出口 IP 关联 | 可以降低 | 依赖身份与出口解耦 |
| HTTP 明文传输 | 可以保护部分链路 | 不能自动保护目的端处理 |
| 浏览器指纹 | 不能完全解决 | 需要浏览器侧隐私防护 |
| 用户主动登录真实账号 | 不能解决 | 账号行为本身可能暴露身份 |
| 网站行为追踪 | 不能完全解决 | 需要额外的浏览器隐私措施 |
| 运营商流量分析 | 不能完全解决 | 仍可能观察流量元数据 |
| 多方协同关联 | 不能完全解决 | 需要更高级的匿名通信架构 |

所以，trustLens 的产品承诺应该是：

**降低身份与网络活动之间的关联风险，而不是承诺绝对匿名或不可追踪。**

---

## 九、我建议最终采用的产品模块划分

如果从软件工程角度组织研发项目，我会把 trustLens 定义为以下 12 个一级模块：

| 模块编号 | 模块名称 | 核心职责 |
|---|---|---|
| TL-01 | Client Agent | 用户设备接入 |
| TL-02 | Gateway Core | 网关运行时 |
| TL-03 | Isolation Engine | 流量隔离 |
| TL-04 | Identity Engine | 身份解耦 |
| TL-05 | Encryption Engine | 加密传输 |
| TL-06 | DNS Privacy Engine | DNS 隐私保护 |
| TL-07 | Egress Engine | 出口管理 |
| TL-08 | Policy Engine | 策略管理 |
| TL-09 | Leak Protection Engine | 隐私防泄漏 |
| TL-10 | Data Minimization Engine | 数据最小化 |
| TL-11 | Management Console | 管理控制台 |
| TL-12 | Audit & Monitoring | 安全审计与监控 |

## 十、下一步：建议先确定三个核心架构问题

在真正开始编码之前，有三个问题会直接决定 trustLens 的架构和技术路线。

{@body const [deployment,setDeployment] = DIL.useState("self-hosted")}
{@body const [scope,setScope] = DIL.useState("device")}
{@body const [isolation,setIsolation] = DIL.useState("namespace")}
  **1. trustLens 首期采用什么部署模式？**
  <radio-group direction="col" value={deployment} onChange={setDeployment}>
    <radio value="self-hosted">Self-hosted：用户自行部署网关</radio>
    <radio value="cloud">Cloud Gateway：由 trustLens 提供云端网关服务</radio>
    <radio value="hybrid">Hybrid：本地网关 + 云端出口节点</radio>
  </radio-group>
  <divider color="subtle"/>
  **2. 首期保护对象是什么？**
  <radio-group direction="col" value={scope} onChange={setScope}>
    <radio value="device">Device-level：保护整台设备的网络流量</radio>
    <radio value="application">Application-level：只保护指定应用</radio>
    <radio value="domain">Domain-level：保护独立隔离域中的流量</radio>
    <radio value="all">三种模式都支持</radio>
  </radio-group>
  <divider color="subtle"/>
  **3. 首期使用什么隔离技术？**
  <radio-group direction="col" value={isolation} onChange={setIsolation}>
    <radio value="namespace">Linux Network Namespace</radio>
    <radio value="container">Docker / Container 隔离</radio>
    <radio value="vm">轻量级 VM 隔离</radio>
    <radio value="hybrid">Namespace + Container 混合架构</radio>
  </radio-group>
  

**我的初步建议：** 如果 trustLens 的核心定位是 Privacy Protection Gateway，而不是浏览器隐私插件，我倾向于：

- 部署模式：Hybrid。
- 保护对象：Domain-level 为核心，兼容 Device-level。
- 隔离技术：Linux Network Namespace + WireGuard + nftables。

这样可以先形成一个可运行、可验证的隐私网关核心，再逐步扩展身份管理、云端出口、隐私审计和多节点能力。

---

If you want, I can:

- 继续列出基础设施与运维详细需求
- 详细说明流量隔离模块的技术实现方案
- 给出 trustLens 各核心模块开发优先级和阶段计划