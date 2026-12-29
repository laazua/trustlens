# 研究：网关配置文件与 CLI 启动入口

## 决策 1：配置格式
- **Decision**：TOML。
- **Rationale**：仓库已有 `config.toml` 约定；Rust 生态成熟。
- **Alternatives considered**：YAML/JSON：增加不必要选择。

## 决策 2：CLI
- **Decision**：最小手写参数解析（`--help`、`run --config <path>`），避免引入 clap 依赖。
- **Rationale**：最小改动、零新增依赖风险。
- **Alternatives considered**：clap：功能多但超出最小范围。

## 决策 3：配置范围
- **Decision**：仅支持最小运行字段（listen_addr、egresses、policy.default_egress_binding_id、可选 allowlist）。
- **Rationale**：让已落地能力可实际运行；复杂编排后续迭代。
