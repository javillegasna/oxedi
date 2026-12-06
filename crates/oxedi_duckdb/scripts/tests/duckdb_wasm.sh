#!/usr/bin/env bash
# Runs the tests of duckdb_wasm.py (standard library only).
# Run: crates/oxedi_duckdb/scripts/tests/duckdb_wasm.sh
set -euo pipefail

exec python3 -m unittest discover -s "$(cd "$(dirname "$0")" && pwd)" -p 'test_*.py'
