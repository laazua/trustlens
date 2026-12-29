# 契约：出口负载均衡

- **C-001**：非空池 MUST 返回候选之一。
- **C-002**：多候选连续分配 MUST 体现分布。
- **C-003**：空池 MUST Fail Closed。
- **C-004**：`LoadBalancer` MUST 可替换。
