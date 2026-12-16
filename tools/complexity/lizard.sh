#!/usr/bin/env bash
# Runs python with the pinned lizard importable; its arguments go to python. complexity.sh and
# the tool's tests both measure through it, so the versions are written only here.
# Needs uv: uvx fetches the pinned versions once and reuses them from its cache.
set -euo pipefail

LIZARD_VERSION="1.24.1"
PYGMENTS_VERSION="2.21.0"
PATHSPEC_VERSION="1.1.1"
PYTHON_VERSION="3.13"

if ! command -v uvx > /dev/null; then
  echo "lizard.sh: uvx is not on the PATH: install uv (https://docs.astral.sh/uv/), then run this again" >&2
  exit 2
fi
exec uvx --python "$PYTHON_VERSION" --from "lizard==$LIZARD_VERSION" \
  --with "pygments==$PYGMENTS_VERSION" --with "pathspec==$PATHSPEC_VERSION" python "$@"
