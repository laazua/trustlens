# 契约：网关配置文件与 CLI 启动入口

- **C-001**：`gateway-entry --help` 输出用法。
- **C-002**：`gateway-entry run --config <path>` 加载合法配置并启动监听。
- **C-003**：缺失/非法配置 MUST 报错并非零退出（Fail Closed）。
- **C-004**：配置加载函数 MUST 拒绝非法字段/缺失必填项。
