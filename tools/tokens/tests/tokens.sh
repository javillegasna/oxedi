#!/usr/bin/env bash
# Runs the tests of check_tokens.py (standard library only).
# Run: tools/tokens/tests/tokens.sh
set -euo pipefail

exec python3 -I -B -m unittest discover -s "$(cd "$(dirname "$0")" && pwd)" -p 'test_*.py'
