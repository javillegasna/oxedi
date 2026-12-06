#!/usr/bin/env bash
# The run phase, inside its container, with no network. It copies the files listed in
# /sandbox/files from the read-only checkout at /src to /work, records them in a baseline repository
# outside /work, runs SANDBOX_CMD in /work, then writes every change to a tracked or new non-ignored
# file as a binary patch to /out/change.patch. The exit status is the command's.
# shellcheck disable=SC1091
. /sandbox/env.sh
set -euo pipefail
mkdir -p "$HOME"
tar -C /src --null --no-recursion -T /sandbox/files -cf - | tar -C /work -xf -
if [ -d /sandbox/node_modules ] && [ -d /work/ui ]; then ln -s /sandbox/node_modules /work/ui/node_modules; fi
base() {
  git -c core.fsmonitor=false -c core.autocrlf=false -c user.name=sandbox -c user.email=sandbox@localhost \
    --git-dir=/tmp/sandbox-base.git --work-tree=/work "$@"
}
base init --quiet
base add --all
base commit --quiet --no-verify --allow-empty --message baseline
cd /work
set +e
bash -c "$SANDBOX_CMD"
status=$?
set -e
base add --all
base diff --cached --binary HEAD > /out/change.patch
exit "$status"
