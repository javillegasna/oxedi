#!/usr/bin/env bash
# Runs the tests of the package tools (standard library only).
# Run: tools/packages/tests/packages.sh
set -euo pipefail

cd "$(dirname "$0")/../../.."
exec python3 -B -I -m unittest discover -s tools/packages/tests -t .
