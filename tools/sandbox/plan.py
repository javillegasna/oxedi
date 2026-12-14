"""Where everything sits inside the containers of the two phases.

Both see the checkout read-only at /src, the dev shell's environment at /sandbox/env.sh and the
directories kept between runs at their places (`KEPT`). The fetch has the network and the shared
download caches writable, and runs fetch.sh, which names each command it runs in /sandbox/fetch/step;
the run has no network, the cargo registry read-only and runs inside.sh, which copies the listed
files to /work, runs the command there and writes what changed to /out/change.patch.
"""

from dataclasses import dataclass
from pathlib import Path

from docker import Container, Mount
from settings import Limits, Tools
from store import CheckoutStore, Store

SCRIPTS = Path(__file__).resolve().parent
HOME = "/tmp/home"
CARGO_HOME = "/sandbox/cargo"
# What each shell keeps between runs: a folder of the checkout's storage at its place in the container.
# node_modules sits outside /work, since a mount point docker makes in /work/ui is not the user's:
# the scripts link ui/node_modules to it. build holds the DuckDB extension the wasm shell builds, which
# the viewer shell's browser test loads.
KEPT = {"target": "/work/target", "venv": "/work/.venv", "venv-docs": "/work/.venv-docs",
        "node_modules": "/sandbox/node_modules", "build": "/work/build"}
KEPT_BY_TOOLS = {
    Tools.DEFAULT: ("target", "venv"),
    Tools.VIEWER: ("target", "venv", "venv-docs", "node_modules", "build"),
    Tools.WASM: ("target", "venv", "build"),
}


@dataclass(frozen=True)
class Request:
    """A run: the checkout it copies, the shell it uses and the command."""

    checkout: Path
    tools: Tools
    command: str


def container_key(own: CheckoutStore) -> str:
    """The hash that ends the storage's name: a container name allows no space or other byte the
    checkout's folder name may hold."""
    return own.root.name.rsplit("-", 1)[-1]


def kept_mounts(own: CheckoutStore, tools: Tools) -> tuple[Mount, ...]:
    return tuple(Mount(own.kept(name), KEPT[name], True) for name in KEPT_BY_TOOLS[tools])


def common(request: Request, env_file: Path, script: str) -> tuple[Mount, ...]:
    return (
        Mount(request.checkout, "/src", False),
        Mount(env_file, "/sandbox/env.sh", False),
        Mount(SCRIPTS / script, f"/sandbox/{script}", False),
    )


def fetch(request: Request, store: Store, env_file: Path, limits: Limits) -> Container:
    own = store.checkout(request.checkout)
    caches = (Mount(store.cache("cargo"), CARGO_HOME, True), Mount(store.cache("uv"), "/sandbox/uv", True),
              Mount(store.cache("bun"), "/sandbox/bun", True))
    return Container(
        name=f"oxedi-sandbox-fetch-{container_key(own)}",
        command=("bash", "/sandbox/fetch.sh", request.tools.value),
        mounts=(*common(request, env_file, "fetch.sh"), *caches, Mount(own.fetch, "/sandbox/fetch", True),
                *kept_mounts(own, request.tools)),
        env=(("HOME", HOME), ("CARGO_HOME", CARGO_HOME), ("UV_CACHE_DIR", "/sandbox/uv"), ("UV_LINK_MODE", "copy"),
             ("UV_NO_CONFIG", "1"), ("BUN_INSTALL_CACHE_DIR", "/sandbox/bun")),
        network=True,
        limits=limits,
    )


def run(request: Request, store: Store, env_file: Path, limits: Limits) -> Container:
    own = store.checkout(request.checkout)
    return Container(
        name=f"oxedi-sandbox-{container_key(own)}",
        command=("bash", "/sandbox/inside.sh"),
        mounts=(*common(request, env_file, "inside.sh"), Mount(own.files, "/sandbox/files", False),
                Mount(store.cache("cargo"), CARGO_HOME, False), Mount(own.out, "/out", True),
                *kept_mounts(own, request.tools)),
        env=(("HOME", HOME), ("CARGO_HOME", CARGO_HOME), ("CARGO_NET_OFFLINE", "true"), ("UV_OFFLINE", "1"),
             ("UV_CACHE_DIR", "/tmp/uv-cache"), ("OXEDI_CHROMIUM_NO_SANDBOX", "1"), ("SANDBOX_CMD", request.command)),
        network=False,
        limits=limits,
    )
