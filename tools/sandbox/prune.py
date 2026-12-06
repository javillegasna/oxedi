"""Removing storage: the automatic prune at the start of every run, and `make sandbox-clean`.

Only entries found inside the store's own folders are removed. A symbolic link is removed as a
link, never followed, and a folder whose root is a link is not scanned at all.
"""

import os
import shutil
from pathlib import Path

from errors import SandboxError
from lock import Busy, locked
from store import CheckoutStore, Store

DAY_S = 86_400


def entries(folder: Path) -> list[Path]:
    if folder.is_symlink() or not folder.is_dir():
        return []
    return sorted(folder.iterdir())


def remove(entry: Path) -> None:
    if entry.is_symlink() or not entry.is_dir():
        entry.unlink()
    else:
        shutil.rmtree(entry)


def unused(entry: Path, days: int, now: float) -> bool:
    return now - entry.lstat().st_mtime > days * DAY_S


def orphaned(entry: Path, days: int, now: float) -> bool:
    """A checkout's storage that is unused, whose record is missing, or whose worktree is gone. A
    storage that holds a patch outlives its worktree until it is unused: the worktree may only be
    unmounted, and the patch may not be applied yet."""
    own = CheckoutStore.at(entry)
    if entry.is_symlink() or not own.record.is_file() or unused(own.record, days, now):
        return True
    return not own.patches() and not Path(os.fsdecode(own.record.read_bytes())).is_dir()


def remove_unlocked(entry: Path) -> bool:
    """Removes a checkout's storage unless a run holds its lock; whether it did. A stray file or
    link is removed as it is."""
    if entry.is_symlink() or not entry.is_dir():
        entry.unlink()
        return True
    try:
        with locked(CheckoutStore.at(entry).lock):
            shutil.rmtree(entry)
    except Busy:
        return False
    return True


def prune(store: Store, keep: CheckoutStore, days: int, now: float) -> list[Path]:
    """Removes every other checkout's orphaned storage, and the clones and shell environments
    unused for `days`; the paths removed."""
    removed = [entry for entry in entries(store.checkouts)
               if entry != keep.root and orphaned(entry, days, now) and remove_unlocked(entry)]
    for entry in entries(store.prs) + entries(store.envs):
        if unused(entry, days, now):
            remove(entry)
            removed.append(entry)
    return removed


def clean_checkout(own: CheckoutStore, checkout: Path) -> None:
    if own.root.exists() and not remove_unlocked(own.root):
        raise SandboxError(f"a sandbox run of {checkout} is in progress", f"storage {own.root}",
                           "wait for it to end, then clean again")


def clean_all(store: Store) -> None:
    if store.root.is_symlink():
        raise SandboxError("the store is a symbolic link", f"{store.root}",
                           "remove the link yourself; the sandbox never follows one")
    if store.root.exists():
        shutil.rmtree(store.root)
