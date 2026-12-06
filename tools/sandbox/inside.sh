#!/usr/bin/env bash
# The run phase, inside its container, with no network. It copies the files listed in
# /sandbox/files from the read-only checkout at /src to /work, records them in a baseline repository
# outside /work, runs SANDBOX_CMD in /work, then writes every change to a tracked or new non-ignored
# file as a binary patch to /out/change.patch, renamed into place only once complete. The exit
# status is the command's, also when the changes cannot be recorded. SANDBOX_ROOT prefixes every
# path; only the tests set it.
root=${SANDBOX_ROOT:-}
# shellcheck disable=SC1091
. "$root/sandbox/env.sh"
set -euo pipefail
mkdir -p "$HOME"
tar -C "$root/src" --null --no-recursion -T "$root/sandbox/files" -cf - | tar -C "$root/work" -xf -
if [ -d "$root/sandbox/node_modules" ] && [ -d "$root/work/ui" ]; then
  ln -s "$root/sandbox/node_modules" "$root/work/ui/node_modules"
fi
base() {
  git -c core.fsmonitor=false -c core.autocrlf=false -c user.name=sandbox -c user.email=sandbox@localhost \
    --git-dir="$root/tmp/sandbox-base.git" --work-tree="$root/work" "$@"
}
base init --quiet
base add --all
base commit --quiet --no-verify --allow-empty --message baseline
cd "$root/work"
set +e
bash -c "$SANDBOX_CMD"
status=$?
if ! { base add --all && base diff --cached --binary HEAD > "$root/out/change.patch.partial"; } 2> "$root/tmp/record.err"; then
  echo "sandbox: could not record the changes: $(tr '\n' ' ' < "$root/tmp/record.err")" >&2
  exit "$status"
fi
mv "$root/out/change.patch.partial" "$root/out/change.patch"
exit "$status"
