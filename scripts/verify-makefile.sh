#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

fail() {
  echo "[verify-makefile] FAIL: $*" >&2
  exit 1
}

echo "[verify-makefile] checking make help..."
help_output="$(make help)"
for target in help test build package clean; do
  grep -qE "^  ${target}[[:space:]]" <<<"$help_output" || fail "make help missing target: ${target}"
done

echo "[verify-makefile] checking package fails without build..."
if make package BIN=/nonexistent/gateway-entry >/dev/null 2>&1; then
  fail "make package should fail when binary is missing"
fi

echo "[verify-makefile] checking make build and make package..."
make build >/dev/null
make package >/dev/null

archive="$(find dist -maxdepth 1 -name 'gateway-entry-*.tar.gz' -print -quit)"
[[ -n "$archive" ]] || fail "no archive generated under dist/"
listing="$(tar -tzf "$archive")"
grep -qx 'gateway-entry/gateway-entry' <<<"$listing" || fail "archive missing binary: $listing"
grep -qx 'gateway-entry/config.example.toml' <<<"$listing" || fail "archive missing config.example.toml: $listing"

echo "[verify-makefile] checking make clean..."
make clean >/dev/null
[[ ! -d dist ]] || fail "make clean did not remove dist/"

echo "[verify-makefile] PASS"
