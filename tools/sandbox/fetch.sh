#!/usr/bin/env bash
# The fetch phase, inside its container, with the network and the checkout read-only at /src. It
# downloads and installs without running any code of the checkout: cargo builds nothing in a fetch
# and starts in / so no .cargo of the checkout applies, uv installs wheels only (--no-build), and Bun
# runs no package script. The venvs and node_modules start empty: the host empties them first.
# Before each command it writes the command's name to /sandbox/fetch/step, so that the host can say
# what a failure of that command means (failure.py holds a hint per name).
# usage: fetch.sh {default,viewer,wasm}
# shellcheck disable=SC1091
. /sandbox/env.sh
set -euo pipefail
step() { printf '%s\n' "$1" > /sandbox/fetch/step; }
cd /
mkdir -p "$HOME"
step cargo
cargo fetch --locked --manifest-path /src/Cargo.toml
step uv
uv venv --quiet --python python3.13 /work/.venv
uv pip install --quiet --python /work/.venv/bin/python --no-build --group /src/crates/oxedi_py/pyproject.toml:contributor
if [ "$1" = viewer ]; then
  uv venv --quiet --python python3.13 /work/.venv-docs
  uv pip install --quiet --python /work/.venv-docs/bin/python --no-build --require-hashes -r /src/docs/requirements.txt
  touch /work/.venv-docs/.ready
  if [ -f /src/ui/bun.lock ]; then
    mkdir -p /work/ui
    ln -s /sandbox/node_modules /work/ui/node_modules
    cp /src/ui/package.json /src/ui/bun.lock /work/ui/
    step bun
    bun install --frozen-lockfile --ignore-scripts --cwd /work/ui
  fi
fi
