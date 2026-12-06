#!/usr/bin/env bash
# Runs the sandbox's unit tests (standard library only, a fake docker, temporary directories).
set -euo pipefail
cd "$(dirname "$0")/.."
python3 -I -m unittest discover --start-directory tests --top-level-directory . --quiet
