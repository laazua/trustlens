# 契约：网关候选出口选择接线

- **C-001**：注入 selector 时，转发候选顺序 MUST 以 selector 结果为准。
- **C-002**：selector 返回空 MUST Fail Closed。
- **C-003**：未注入 selector MUST 保持既有行为。
- **C-004**：不得绕过 allowlist/domain policy/kill switch/审计。
