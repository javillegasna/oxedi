#!/usr/bin/env bash
# Proves the run phase's isolation from inside a run: one line per property, "ok" or "FAIL";
# the exit status is 1 when any line fails.
# usage: check.sh HOST_HOME
# The property functions run through check(), which shellcheck cannot see.
# shellcheck disable=SC2329
set -uo pipefail
failed=0
check() {
  if "${@:2}" > /dev/null 2>&1; then echo "ok   $1"; else echo "FAIL $1"; failed=1; fi
}
no_network() { ! timeout 5 bash -c 'exec 3<>/dev/tcp/1.1.1.1/443' && [ "$(ls /sys/class/net)" = lo ]; }
not_writable() { ! touch "$1/.sandbox-check"; }
not_root() { [ "$(id -u)" != 0 ]; }
# The checkout and the storage are binds of folders inside the home: only the home itself counts.
no_host_home() { [ ! -e "$1" ] && awk -v home="$1" '$4 == home || $5 == home { found = 1 } END { exit found }' /proc/self/mountinfo; }
check "no network: no route out, only the loopback interface" no_network
check "checkout read-only: /src refuses a write" not_writable /src
check "root read-only: / refuses a write" not_writable /
check "Nix store read-only: /nix refuses a write" not_writable /nix
check "not root: uid $(id -u)" not_root
check "no host home: $1 is neither present nor mounted" no_host_home "$1"
exit "$failed"
