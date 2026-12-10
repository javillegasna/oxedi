#!/usr/bin/env bash
# Checks ubuntu-package-sources.sh against a temporary directory. Run: .github/scripts/tests/ubuntu-package-sources.sh
set -uo pipefail

script="$(cd "$(dirname "$0")/.." && pwd)/ubuntu-package-sources.sh"
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
failed=0

fail() {
  echo "FAIL: $1"
  failed=1
}

printf 'ID=ubuntu\nVERSION_CODENAME=fakecodename\n' > "$dir/os-release"
printf 'ID=ubuntu\n' > "$dir/os-release-no-codename"
: > "$dir/keyring.gpg"

run() {
  local sources=$1 os_release=$2 keyring=$3
  SUDO="" UBUNTU_SOURCES_FILE="$sources" OS_RELEASE_FILE="$os_release" KEYRING_FILE="$keyring" \
    "$script" 2>&1
}

# An empty file is written with the four suites of the codename.
: > "$dir/empty.sources"
out=$(run "$dir/empty.sources" "$dir/os-release" "$dir/keyring.gpg") || fail "empty file: exit status $?"
case "$out" in *"was empty"*) ;; *) fail "empty file: the message does not say it was written: $out" ;; esac
for suite in fakecodename fakecodename-updates fakecodename-backports fakecodename-security; do
  grep -qw "$suite" "$dir/empty.sources" || fail "empty file: suite $suite is not written"
done
grep -q "^Signed-By: $dir/keyring.gpg$" "$dir/empty.sources" || fail "empty file: Signed-By is not the keyring"
grep -q 'Components: main universe restricted multiverse' "$dir/empty.sources" || fail "empty file: components missing"

# A missing file is written too.
out=$(run "$dir/missing.sources" "$dir/os-release" "$dir/keyring.gpg") || fail "missing file: exit status $?"
[ -s "$dir/missing.sources" ] || fail "missing file: nothing written"

# A file with content stays byte for byte.
printf 'Types: deb\nURIs: http://mirror.example/ubuntu\n' > "$dir/full.sources"
cp "$dir/full.sources" "$dir/full.expected"
out=$(run "$dir/full.sources" "$dir/os-release" "$dir/keyring.gpg") || fail "file with content: exit status $?"
cmp -s "$dir/full.sources" "$dir/full.expected" || fail "file with content: changed"
case "$out" in *"left unchanged"*) ;; *) fail "file with content: the message does not say it is unchanged: $out" ;; esac

# A missing codename fails with its message and writes nothing.
: > "$dir/nocodename.sources"
if out=$(run "$dir/nocodename.sources" "$dir/os-release-no-codename" "$dir/keyring.gpg"); then
  fail "missing codename: must fail"
fi
case "$out" in *"has no VERSION_CODENAME"*) ;; *) fail "missing codename: wrong message: $out" ;; esac
[ ! -s "$dir/nocodename.sources" ] || fail "missing codename: wrote the file"

# A missing keyring fails with its message and writes nothing.
: > "$dir/nokeyring.sources"
if out=$(run "$dir/nokeyring.sources" "$dir/os-release" "$dir/absent.gpg"); then
  fail "missing keyring: must fail"
fi
case "$out" in *"keyring $dir/absent.gpg is missing"*) ;; *) fail "missing keyring: wrong message: $out" ;; esac
[ ! -s "$dir/nokeyring.sources" ] || fail "missing keyring: wrote the file"

if [ "$failed" -eq 0 ]; then echo "ubuntu-package-sources: ok"; fi
exit "$failed"
