# 研究：出口审计

## 决策 1：存储形态

- **Decision**：进程内有界 `VecDeque<EgressAuditRecord>` + `Mutex`，实现 `AuditSink` trait。
- **Rationale**：最小可测，无外部依赖；满足“最近记录可查询”。
- **Alternatives considered**：
  - 外部日志/DB：超出本期范围。
  - 无界存储：内存风险。

## 决策 2：记录点

- **Decision**：在 proxy 决策点记录：allowlist 拒绝、策略解析拒绝/无匹配、上游连接失败、转发建立成功（allowed）。
- **Rationale**：覆盖 FR-002 三类结果。
- **Alternatives considered**：
  - 仅记录拒绝：缺少 allowed 审计。

## 决策 3：脱敏

- **Decision**：记录仅包含目标域名/端口、出口 id（如有）、结果、原因摘要；不记录凭据、header、body。
- **Rationale**：满足 FR-004/SC-002。
- **Alternatives considered**：
  - 全量请求记录：隐私风险。

## 决策 4：接入方式

- **Decision**：`GatewayEntry` 持有 `Arc<dyn AuditSink>`（默认 no-op 或内存 store）；测试注入内存 store 并读取。
- **Rationale**：接口隔离，可测，不影响现有构造（提供兼容构造）。
- **Alternatives considered**：
  - 全局单例：破坏隔离与测试性。
