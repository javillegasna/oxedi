#!/usr/bin/env bash
# Writes the Ubuntu package sources of the running release when the sources file is missing or
# empty, so apt can find the packages that are not preinstalled. A file with content is left
# untouched.
# Environment (defaults are the real paths):
#   UBUNTU_SOURCES_FILE  /etc/apt/sources.list.d/ubuntu.sources
#   OS_RELEASE_FILE      /etc/os-release
#   KEYRING_FILE         /usr/share/keyrings/ubuntu-archive-keyring.gpg
#   SUDO                 command that runs the write with privileges (default sudo; empty when
#                        the caller is already allowed to write, as root or a test is)
set -euo pipefail

sources=${UBUNTU_SOURCES_FILE:-/etc/apt/sources.list.d/ubuntu.sources}
os_release=${OS_RELEASE_FILE:-/etc/os-release}
keyring=${KEYRING_FILE:-/usr/share/keyrings/ubuntu-archive-keyring.gpg}
sudo_cmd=${SUDO-sudo}

fail() {
  echo "ubuntu-package-sources: $1" >&2
  exit 1
}

if [ -s "$sources" ]; then
  echo "ubuntu-package-sources: $sources has content; left unchanged"
  exit 0
fi

[ -r "$os_release" ] || fail "cannot read $os_release; run this on an Ubuntu runner"
# A subshell keeps the os-release variables out of this script.
read -r id codename < <(
  # shellcheck disable=SC1090
  . "$os_release"
  echo "${ID:-} ${VERSION_CODENAME:-}"
)
[ "$id" = ubuntu ] || fail "$os_release says ID=${id:-unset}, not ubuntu; run this on an Ubuntu runner"
[ -n "$codename" ] || fail "$os_release has no VERSION_CODENAME; the release cannot be named, check the runner image"
[ -r "$keyring" ] || fail "keyring $keyring is missing; install the ubuntu-keyring package or set KEYRING_FILE"

content="Types: deb
URIs: http://archive.ubuntu.com/ubuntu
Suites: $codename $codename-updates $codename-backports
Components: main universe restricted multiverse
Signed-By: $keyring

Types: deb
URIs: http://security.ubuntu.com/ubuntu
Suites: $codename-security
Components: main universe restricted multiverse
Signed-By: $keyring
"

# shellcheck disable=SC2086 # SUDO is a command word, empty or "sudo"
printf '%s' "$content" | $sudo_cmd tee "$sources" > /dev/null \
  || fail "cannot write $sources; run as a user that may use sudo, or set SUDO to a privileged command"
echo "ubuntu-package-sources: $sources was empty; wrote the $codename sources (archive.ubuntu.com, security.ubuntu.com)"
