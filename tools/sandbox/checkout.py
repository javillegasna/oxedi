"""What the host's git says about a checkout, with git isolated from the host's configuration (no
global or system config, no hooks, no fsmonitor): the files a run copies, the key of the flake's
files, and the clone of a pull request."""

import hashlib
import os
import subprocess
from pathlib import Path

from errors import SandboxError

# The files the dev shells are built from; their hash names a shell's environment file.
FLAKE_FILES = ("flake.nix", "flake.lock", "rust-toolchain.toml")
PASSED = ("PATH", "HOME", "SSH_AUTH_SOCK")
ISOLATED = {"GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": os.devnull, "GIT_TERMINAL_PROMPT": "0"}
OPTIONS = ("-c", f"core.hooksPath={os.devnull}", "-c", "core.fsmonitor=false")


def git(repo: Path, *args: str) -> bytes:
    env = {name: os.environ[name] for name in PASSED if name in os.environ} | ISOLATED
    result = subprocess.run(["git", *OPTIONS, "-C", str(repo), *args], env=env, capture_output=True)
    if result.returncode != 0:
        raise SandboxError(f"git {' '.join(args)} exited {result.returncode}: {result.stderr.decode().strip()}",
                           f"{repo}", "check that the path is a git checkout and the command can run there")
    return result.stdout


def listed_files(checkout: Path) -> list[str]:
    """Tracked files, those of checked-out submodules included, and untracked files git does not
    ignore, relative, each once, that exist. git refuses --others with --recurse-submodules, hence
    two calls."""
    tracked = git(checkout, "ls-files", "-z", "--cached", "--recurse-submodules")
    names = (tracked + git(checkout, "ls-files", "-z", "--others", "--exclude-standard")).split(b"\0")
    unique = dict.fromkeys(os.fsdecode(name) for name in names if name)
    return [name for name in unique if os.path.lexists(checkout / name)]


def flake_key(root: Path) -> str:
    digest = hashlib.sha256()
    for name in FLAKE_FILES:
        digest.update((root / name).read_bytes())
    return digest.hexdigest()[:16]


def clone_pull_request(source: Path, number: int, into: Path) -> None:
    """Clones `source` into `into` once, then fetches pull request `number` from `source`'s origin
    and checks it out detached."""
    url = git(source, "remote", "get-url", "origin").decode().strip()
    if not (into / ".git").is_dir():
        git(source, "clone", "--quiet", "--no-checkout", "--no-hardlinks", "--template=", "--", str(source), str(into))
    git(into, "fetch", "--quiet", "--no-tags", "--", url, f"pull/{number}/head")
    git(into, "checkout", "--quiet", "--force", "--detach", "FETCH_HEAD")
    os.utime(into)
