#!/usr/bin/env bash
# Runs the tests of areas.py (standard library only, temporary git repositories).
# Run: tools/checks/tests/checks.sh
set -euo pipefail

exec python3 -I -B -m unittest discover -s "$(cd "$(dirname "$0")" && pwd)" -p 'test_*.py'
