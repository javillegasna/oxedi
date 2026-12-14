"""The one module that calls Docker, through the `docker` on PATH and whatever DOCKER_HOST the
caller's environment gives: the daemon's size, the Nix environment of a dev shell, and the
hardened containers of the fetch and run phases."""

import json
import os
import subprocess
from dataclasses import dataclass
from pathlib import Path

from errors import SandboxError
from settings import Daemon, DaemonId, Limits

# Both images are pinned by digest. Nix runs only in the first, with the store in a named volume;
# the phases run in the second, with that volume read-only at /nix.
NIX_IMAGE = "nixos/nix@sha256:746280551ddc1c72177d1a597c05eacac86dfaa18d5d649bf86411278bcd5470"
RUN_IMAGE = "ubuntu@sha256:168a88cc61bdd95c8f871e3903d4e0a525e340c2b28a70dadd6d1503ecc7c391"
NIX_VOLUME = "oxedi-sandbox-nix"
# The container cannot make the namespaces Nix's build sandbox needs; substitutes come signed.
NIX_CONFIG = "experimental-features = nix-command flakes\nsandbox = false\nmax-jobs = auto"
TIMEOUT_STATUS = 124
INTERRUPT_STATUS = 130


@dataclass(frozen=True)
class Mount:
    source: Path
    target: str
    writable: bool

    def args(self) -> list[str]:
        """The --mount option; Docker reads its value as comma-separated fields, so a path with a
        comma, a quote, a space or a line break is refused."""
        if any(character in str(self.source) for character in ',"\' \n'):
            raise SandboxError(f"the path {str(self.source)!r} holds a comma, a quote, a space or a line break",
                               f"the mount at {self.target}",
                               "move the checkout, or set XDG_CACHE_HOME, to a path without them")
        return ["--mount", f"type=bind,src={self.source},dst={self.target}" + ("" if self.writable else ",readonly")]


@dataclass(frozen=True)
class Container:
    name: str
    command: tuple[str, ...]
    mounts: tuple[Mount, ...]
    env: tuple[tuple[str, str], ...]
    network: bool
    limits: Limits


def docker(*args: str) -> subprocess.CompletedProcess[str]:
    try:
        return subprocess.run(["docker", *args], capture_output=True, text=True)
    except FileNotFoundError as error:
        raise SandboxError("docker is not on PATH", "the host", "install Docker or put its CLI on PATH") from error


def daemon() -> Daemon:
    result = docker("info", "--format", "{{json .}}")
    if result.returncode != 0:
        raise SandboxError(f"the Docker daemon did not answer: {result.stderr.strip()}",
                           f"DOCKER_HOST={os.environ.get('DOCKER_HOST', 'unset')}",
                           "start the daemon or point DOCKER_HOST at one that runs")
    info = json.loads(result.stdout)
    identity = DaemonId(id=str(info["ID"]), host=os.environ.get("DOCKER_HOST", ""))
    return Daemon(cpus=int(info["NCPU"]), memory_bytes=int(info["MemTotal"]), identity=identity)


def nix_env(shell: str, flake_root: Path, files: tuple[str, ...]) -> str:
    """`nix print-dev-env` of `shell`, from the flake's files alone, in the Nix image with the
    network; Nix's progress goes to the terminal."""
    mounts = [a for name in files for a in Mount(flake_root / name, f"/flake/{name}", False).args()]
    argv = ["docker", "run", "--rm", "--security-opt", "no-new-privileges",
            "--mount", f"type=volume,src={NIX_VOLUME},dst=/nix", *mounts, "--env", f"NIX_CONFIG={NIX_CONFIG}",
            NIX_IMAGE, "nix", "print-dev-env", "--no-update-lock-file", f"path:/flake#{shell}"]
    result = subprocess.run(argv, stdout=subprocess.PIPE, text=True)
    if result.returncode != 0:
        raise SandboxError(f"nix print-dev-env .#{shell} exited {result.returncode}", f"the flake in {flake_root}",
                           "read Nix's output above; flake.lock must be up to date (nix flake lock)")
    return result.stdout


def user() -> str:
    """The host's uid and gid; root is refused, since the container would run as root."""
    if os.getuid() == 0:
        raise SandboxError("the sandbox was started as root (uid 0)", "the host user",
                           "run make sandbox as your own user, without sudo")
    return f"{os.getuid()}:{os.getgid()}"


def hardened(container: Container) -> list[str]:
    memory = f"{container.limits.memory_gb}g"
    network = [] if container.network else ["--network", "none"]
    return [
        "--rm", "--init", "--name", container.name, "--user", user(),
        "--read-only", "--cap-drop", "ALL", "--security-opt", "no-new-privileges", *network,
        "--pids-limit", "4096", "--memory", memory, "--memory-swap", memory, "--cpus", str(container.limits.cpus),
        "--tmpfs", "/tmp:rw,exec,nosuid,nodev,size=4g",
        "--tmpfs", f"/work:rw,exec,nosuid,nodev,size=4g,uid={os.getuid()},gid={os.getgid()}",
        "--mount", f"type=volume,src={NIX_VOLUME},dst=/nix,readonly", "--workdir", "/work",
    ]


def argv(container: Container) -> list[str]:
    env = [a for name, value in container.env for a in ("--env", f"{name}={value}")]
    mounts = [a for mount in container.mounts for a in mount.args()]
    return ["docker", "run", *hardened(container), *env, *mounts, RUN_IMAGE, *container.command]


def run(container: Container) -> int:
    """Runs the container in the foreground; on the timeout or Ctrl-C it is killed."""
    process = subprocess.Popen(argv(container))
    try:
        return process.wait(timeout=container.limits.timeout_s)
    except subprocess.TimeoutExpired:
        status = TIMEOUT_STATUS
    except KeyboardInterrupt:
        status = INTERRUPT_STATUS
    docker("kill", container.name)
    process.wait()
    return status


def remove_nix_volume() -> None:
    result = docker("volume", "rm", "--force", NIX_VOLUME)
    if result.returncode != 0:
        raise SandboxError(f"docker volume rm {NIX_VOLUME} failed: {result.stderr.strip()}", "the Docker daemon",
                           "stop the containers that use it, then clean again")
