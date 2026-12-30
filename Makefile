SHELL := /bin/bash
.DEFAULT_GOAL := help

VERSION := $(shell sed -n 's/^version = "\(.*\)"/\1/p' crates/gateway-entry/Cargo.toml | head -1)
PLATFORM := $(shell uname -s | tr '[:upper:]' '[:lower:]')-$(shell uname -m)
BIN := target/release/gateway-entry
ARCHIVE := dist/gateway-entry-$(VERSION)-$(PLATFORM).tar.gz

.PHONY: help fmt fmt-check test check build package e2e clean verify

help: ## 显示可用目标
	@awk 'BEGIN { FS = ":.*## " } /^[a-zA-Z0-9_-]+:.*## / { printf "  %-12s %s\n", $$1, $$2 }' $(MAKEFILE_LIST)

fmt: ## 格式化代码
	cargo fmt --all

fmt-check: ## 检查代码格式
	cargo fmt --all -- --check

test: ## 运行工作区测试
	cargo test --workspace

check: test ## 运行测试检查（test 别名）

build: ## 构建 gateway-entry 发布二进制
	cargo build --release -p gateway-entry

package: ## 打包发布产物到 dist/
	@if [[ ! -x "$(BIN)" ]]; then echo "error: $(BIN) 不存在，请先运行 make build" >&2; exit 1; fi
	@mkdir -p dist
	@stage=$$(mktemp -d) && mkdir -p "$$stage/gateway-entry" && cp "$(BIN)" config.example.toml "$$stage/gateway-entry/" && tar -czf "$(ARCHIVE)" -C "$$stage" gateway-entry && rm -rf "$$stage"
	@echo "package: $(ARCHIVE)"

e2e: ## 运行本地端到端验收
	bash scripts/e2e-gateway-acceptance.sh

clean: ## 清理打包产物
	rm -rf dist

verify: ## 自动验证 Makefile 关键目标
	bash scripts/verify-makefile.sh
