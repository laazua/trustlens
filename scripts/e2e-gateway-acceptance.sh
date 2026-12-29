#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

echo "[e2e] running local gateway-entry acceptance tests (no external network)..."
cargo test -p gateway-entry --test e2e_acceptance

if [[ "${RUN_REAL_PROXY_SMOKE:-0}" == "1" ]]; then
  if [[ -z "${PROXY_URL:-}" ]]; then
    echo "[e2e] RUN_REAL_PROXY_SMOKE=1 requires PROXY_URL" >&2
    exit 2
  fi
  echo "[e2e] running real proxy smoke test (external network)..."
  cargo test -p proxy-access --test real_proxy_access -- --ignored --nocapture
fi

echo "[e2e] PASS"
