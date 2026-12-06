"""One run of a checkout at a time: an exclusive flock on its storage's lock file."""

import fcntl
import os
from collections.abc import Iterator
from contextlib import contextmanager
from pathlib import Path

from errors import SandboxError


class Busy(Exception):
    """Another process holds the lock."""


@contextmanager
def locked(path: Path) -> Iterator[None]:
    """Holds the lock on `path` while the block runs; raises Busy when another process holds it."""
    path.parent.mkdir(parents=True, exist_ok=True)
    descriptor = os.open(path, os.O_RDWR | os.O_CREAT, 0o600)
    try:
        fcntl.flock(descriptor, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except BlockingIOError as error:
        os.close(descriptor)
        raise Busy(str(path)) from error
    try:
        yield
    finally:
        os.close(descriptor)


@contextmanager
def held(path: Path, checkout: Path) -> Iterator[None]:
    """`locked`, refusing with the reason when a run of `checkout` already holds it."""
    try:
        with locked(path):
            yield
    except Busy as busy:
        raise SandboxError(f"another sandbox run of {checkout} is in progress", f"lock {busy}",
                           "wait for it to end, then run again") from busy
