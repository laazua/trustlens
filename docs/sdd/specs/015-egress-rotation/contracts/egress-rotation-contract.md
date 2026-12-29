# 契约：出口轮换

## 契约要求

- **C-001**：非空池 MUST 返回候选之一。
- **C-002**：多候选连续选择 MUST 体现轮换。
- **C-003**：空池 MUST Fail Closed 返回错误。
- **C-004**：`RotationPolicy` MUST 可替换实现。

## 验证契约

- round-robin 顺序循环。
- 空池错误。
- 自定义策略可替换。
