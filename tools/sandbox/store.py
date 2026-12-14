"""The sandbox's storage on the host, the one module that knows its paths:

    ${XDG_CACHE_HOME:-~/.cache}/oxedi-sandbox/
      shared/cargo, shared/uv, shared/bun   download caches every checkout shares
      shared/env/<tools>-<key>.sh           a dev shell's environment, keyed by the flake's files
      checkouts/<name>-<hash>/              one checkout: its worktree path, lock, file list, patch,
                                            the fetch's current command, and target, venvs, node_modules and build kept between runs
      prs/<number>/                         the clone `make sandbox-pr` tests
"""

import hashlib
import os
from collections.abc import Mapping
from dataclasses import dataclass
from pathlib import Path

from settings import Tools


def store_root(env: Mapping[str, str]) -> Path:
    """An absolute XDG_CACHE_HOME, else ~/.cache, as the XDG specification says."""
    xdg = env.get("XDG_CACHE_HOME", "")
    return (Path(xdg) if os.path.isabs(xdg) else Path.home() / ".cache") / "oxedi-sandbox"


@dataclass(frozen=True)
class CheckoutStore:
    """The storage of one checkout. `record` holds the checkout's path, and its age is the
    checkout's last run; `files` lists the files a run copies, NUL-separated; `patch` is where the
    run writes its changes, which the host then keeps under a name of its own (`kept_patch`); `fetch`
holds the name of the fetch's current command (`fetch_step`)."""

    root: Path
    record: Path
    lock: Path
    files: Path
    out: Path
    patch: Path
    fetch: Path

    @staticmethod
    def at(root: Path) -> "CheckoutStore":
        return CheckoutStore(root, root / "worktree", root / "lock", root / "files", root / "out",
                             root / "out" / "change.patch", root / "fetch")

    @property
    def fetch_step(self) -> Path:
        """Where the fetch writes the name of the command it is running."""
        return self.fetch / "step"

    def kept_patch(self, stamp: str) -> Path:
        return self.out / f"change-{stamp}.patch"

    def patches(self) -> list[Path]:
        """The patches kept from earlier runs, oldest first."""
        return sorted(self.out.glob("change-*.patch")) if self.out.is_dir() else []

    def kept(self, name: str) -> Path:
        """A directory kept between runs (target, venv, venv-docs, node_modules, build)."""
        return self.root / name

    def prepare(self, checkout: Path, kept: tuple[str, ...]) -> None:
        for directory in (self.out, self.fetch, *(self.kept(name) for name in kept)):
            directory.mkdir(parents=True, exist_ok=True)
        self.record.write_text(str(checkout))


@dataclass(frozen=True)
class Store:
    root: Path
    checkouts: Path
    prs: Path
    envs: Path

    @staticmethod
    def at(root: Path) -> "Store":
        return Store(root, root / "checkouts", root / "prs", root / "shared" / "env")

    def cache(self, name: str) -> Path:
        """A shared download cache (cargo, uv, bun), made when missing."""
        path = self.root / "shared" / name
        path.mkdir(parents=True, exist_ok=True)
        return path

    def checkout(self, checkout: Path) -> CheckoutStore:
        digest = hashlib.sha256(str(checkout).encode()).hexdigest()[:12]
        return CheckoutStore.at(self.checkouts / f"{checkout.name}-{digest}")

    def pr(self, number: int) -> Path:
        return self.prs / str(number)

    def env_file(self, tools: Tools, key: str) -> Path:
        return self.envs / f"{tools.value}-{key}.sh"
