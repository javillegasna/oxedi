"""A dev shell's environment file and the Docker daemon whose Nix volume holds its tools.

The file is shared by every daemon, the volume belongs to one, so the file's first line, a comment
the shell skips, records the daemon that built it, and a run under another daemon is refused."""

from pathlib import Path

from errors import SandboxError
from settings import DaemonId

RECORD = "# built under the Docker daemon "


def recorded(identity: DaemonId) -> str:
    """The first line of an environment file `identity` built: its ID, a tab, its DOCKER_HOST."""
    return f"{RECORD}{identity.id}\t{identity.host}\n"


def check_builder(path: Path, tools: str, current: DaemonId) -> None:
    """Refuses `path` unless its first line records `current`'s ID; a different DOCKER_HOST that
    reaches the same daemon is the same daemon."""
    first = path.read_text().partition("\n")[0]
    if not first.startswith(RECORD) or "\t" not in first:
        raise SandboxError(f"the {tools} shell's environment records no Docker daemon, so its tools may be in "
                           f"another daemon's Nix volume, not in that of {current.said()}", str(path),
                           f"delete {path}, and this daemon builds the environment again and records itself")
    built_id, _, built_host = first.removeprefix(RECORD).partition("\t")
    builder = DaemonId(id=built_id, host=built_host)
    if builder.id != current.id:
        raise SandboxError(f"the {tools} shell's environment was built under the Docker daemon {builder.said()}, "
                           f"whose Nix volume holds its tools, not under this one, {current.said()}", str(path),
                           f"run under the daemon that built it, with {builder.reached()}, "
                           f"or delete {path} so that this daemon builds its own")
