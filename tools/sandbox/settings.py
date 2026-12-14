"""What a run is asked for: the tool shell, the command, and the limits read from the environment."""

from collections.abc import Mapping
from dataclasses import dataclass
from enum import Enum

from errors import SandboxError

GB = 1_000_000_000


class Tools(Enum):
    """The dev shell of flake.nix a run uses."""

    DEFAULT = "default"
    VIEWER = "viewer"
    WASM = "wasm"

    @staticmethod
    def named(name: str) -> "Tools":
        for tools in Tools:
            if tools.value == name:
                return tools
        choices = ", ".join(t.value for t in Tools)
        raise SandboxError(f"TOOLS={name!r} names no shell", "make sandbox", f"use one of {choices}")


@dataclass(frozen=True)
class DaemonId:
    """Which Docker daemon answers: its engine ID, and the DOCKER_HOST that reached it."""

    id: str
    host: str

    def reached(self) -> str:
        """How the caller reached it, as the variable is set: `DOCKER_HOST=...`, or unset."""
        return "DOCKER_HOST unset" if self.host == "" else f"DOCKER_HOST={self.host}"

    def said(self) -> str:
        return f"{self.id} ({self.reached()})"


@dataclass(frozen=True)
class Daemon:
    """What the Docker daemon offers, and which one it is."""

    cpus: int
    memory_bytes: int
    identity: DaemonId


@dataclass(frozen=True)
class Limits:
    cpus: int
    memory_gb: int
    timeout_s: int
    prune_days: int


def number(env: Mapping[str, str], name: str, default: int) -> int:
    """The whole number above zero in `env[name]`, or `default` when the variable is absent."""
    if name not in env:
        return default
    value = env[name]
    if not value.isdecimal() or int(value) < 1:
        raise SandboxError(f"{name}={value!r} is not a whole number above zero", "the environment of make",
                           f"set {name} to a positive whole number or unset it")
    return int(value)


def at_most(env: Mapping[str, str], name: str, default: int, ceiling: int, unit: str) -> int:
    """`number`, refused when above what the Docker daemon has."""
    value = number(env, name, default)
    if value > ceiling:
        raise SandboxError(f"{name}={value} is more than the Docker daemon's {ceiling} {unit}",
                           "the environment of make", f"set {name} to {ceiling} or less, or unset it")
    return value


def limits(env: Mapping[str, str], daemon: Daemon) -> Limits:
    """Half the daemon's CPUs and 60 % of its memory unless SANDBOX_CPUS or SANDBOX_MEMORY (GB) say
    otherwise; an hour unless SANDBOX_TIMEOUT (seconds) does; a week of disuse before a checkout's
    storage is pruned unless SANDBOX_PRUNE_DAYS does."""
    return Limits(
        cpus=at_most(env, "SANDBOX_CPUS", max(1, daemon.cpus // 2), daemon.cpus, "CPUs"),
        memory_gb=at_most(env, "SANDBOX_MEMORY", max(1, daemon.memory_bytes * 6 // (10 * GB)),
                          max(1, daemon.memory_bytes // GB), "GB"),
        timeout_s=number(env, "SANDBOX_TIMEOUT", 3600),
        prune_days=number(env, "SANDBOX_PRUNE_DAYS", 7),
    )


def command(env: Mapping[str, str], name: str, variable: str) -> str:
    """The command in `env[name]`, which make fills from its `variable`; an empty one is refused."""
    value = env.get(name, "").strip()
    if not value:
        raise SandboxError(f"{variable} is empty", "the make command line",
                           f'pass the command to run, as {variable}="make gates"')
    return value
