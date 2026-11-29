# The sandbox

`make sandbox` runs this checkout's build and tests inside a throwaway Docker container. This
page is the reference for how a run works: its variables, its containers, what it keeps
read-only, its audit and its limits. [CONTRIBUTING.md](../../CONTRIBUTING.md#sandbox) says when to
use it and holds the command block.

## Command-line variables

`CMD` reaches the container's `bash -c` as written, with no other quoting layer; `$$` is a
literal `$`. `CMD` for `sandbox`, and `PR`, `REF`, `HEAD`, `TARGET` and `CONFIRM` for `sandbox-pr`,
are read from the command line only, like `IMAGE`: one left in your shell is refused with exit 2
and one line before any docker command, for example `sandbox-pr: CONFIRM is read from the command
line only; pass it as make sandbox-pr CONFIRM=yes`. GNU make takes a variable assigned in an
exported `MAKEFLAGS` or `GNUMAKEFLAGS` as one from the command line, so the top-level make refuses
those too, `IMAGE` included, naming the variable and saying to unset the one that holds it. On Linux
the check reads the environment make started with, from `/proc`; on another host with GNU make 4.4
or later, an assignment in an exported `MAKEFLAGS` cannot be told apart from the command line, so
there only the origin check holds.

## What the container is

A pinned image (`tools/sandbox/Dockerfile`: Ubuntu 24.04, the Rust
version `rust-toolchain.toml` pins, CPython 3.11 and 3.13, uv, cargo-deny and pip-audit;
no `git`), tagged with the hash of its Dockerfile, `pip-audit.txt` and `rust-toolchain.toml`. The container runs as you, with a read-only root, no capabilities, no new
privileges, the default seccomp profile and limits on processes, memory and CPUs. It gets a fixed
environment, never a variable of your shell, and no part of your home other than its own storage:
no `~/.ssh`, `~/.pypirc`, `~/.config/gh`, Docker socket or the private samples.

`IMAGE=viewer` runs in a second image, `tools/sandbox/Dockerfile.viewer`, built `FROM` the base
image's exact tag, which it leaves unchanged: Node 24 and Bun by version and SHA-256, Playwright's
`chromium-headless-shell` at the revision the `playwright==` pin of `docs/requirements.txt`
installs (checked by the SHA-256 of the installed tree), and the `wasm32-unknown-unknown` target,
`wasm-bindgen` and `wasm-opt` at the versions and SHA-256s of
`crates/oxedi_wasm/scripts/install_tools.sh`, which `make sandbox-image-viewer` reads on the host
(the image never runs that script). It is tagged `oxedi-sandbox-viewer:<hash>` of the base tag,
`Dockerfile.viewer`, `tools/sandbox/playwright.txt`, `install_tools.sh` and
`tools/sandbox/viewer_image.py`, and it is amd64 only, because the wasm tools are pinned for
x86_64: on another architecture `make sandbox-image-viewer` refuses with one line naming it, and
with no daemon to ask it says the daemon could not be reached.
`IMAGE` is `base` (the default) or `viewer` and is read from the command line only: any other
value, or an `IMAGE` exported in your shell, is refused with one line before any docker command.
A checkout whose `playwright==` pin, or whose `wasm-bindgen` or `binaryen` pin in `install_tools.sh`,
differs from the one the viewer image was built with is refused before any container, with a line
naming the tool and both versions and saying to run `make sandbox-image-viewer`.

Chromium runs without its own sandbox in the viewer image: its sandbox needs user namespaces, which
a container with no capabilities, no new privileges and the default seccomp profile does not grant,
and the container is already the boundary. The image sets `OXEDI_CHROMIUM_NO_SANDBOX=1`, and only
that variable makes the browser tests start Chromium with `--no-sandbox`; neither the base image
nor the host checks set it.

## Two phases

Each run starts both, each in its own container:

- *fetch*, with the network: the checkout read-only, the repository's `.cargo` masked and no
  project code run. It runs `cargo fetch --locked` and installs wheels only (never an sdist)
  into a fresh `.venv` from the `contributor` group of `crates/oxedi_py/pyproject.toml`. With
  `IMAGE=viewer` it also makes a fresh `.venv-docs` from `docs/requirements.txt`, wheels only and
  with `--require-hashes`, and the stamp `make docs-venv` checks, and, when the checkout tracks
  `ui/bun.lock`, installs the browser interface's dependencies into a fresh `ui/node_modules` with
  `bun install --frozen-lockfile --ignore-scripts`: a lock that does not match `ui/package.json`
  fails, no dependency's install script runs, and an untracked lock installs nothing. Write that
  lock on the host with `bun install --lockfile-only` in `ui/`. Without the network it stops
  with one line; it never falls back to the caches offline.
- *run*, with no network: your command, with the cargo registry read-only.

## What stays read-only

The files your host executes or trusts after a run are bound read-only
over the checkout in both phases: `Makefile`, `make/`, `tools/`, `.cargo/`, `.github/`,
`rust-toolchain.toml`, `Cargo.toml`, `Cargo.lock`, `AGENTS.md`, `CLAUDE.md`, `.claude/`,
`crates/oxedi_py/pyproject.toml`, `.git`, `.gitmodules`, every submodule (the DuckDB targets
include `extension-ci-tools`' makefiles), and every tracked `Cargo.toml`, `Cargo.lock`,
`rust-toolchain`, `pyproject.toml`, `uv.toml`, `.python-version`, `package.json`, `bun.lock`,
`tsconfig.json`, `vite.config.ts`, `vitest.config.ts` and `.cargo/` anywhere, with every tracked
file a host tool loads by its name alone: `conftest.py`, `pytest.ini`, `setup.cfg`, `tox.ini`,
`noxfile.py`, `sitecustomize.py`, `usercustomize.py`, `.envrc`, and Bun's `bunfig.toml` and
`.npmrc` (its registry and preload). The names make and pytest load from the root, `GNUmakefile`,
`makefile` and `conftest.py`, are read-only when present; when absent, the run phase binds a
read-only stand-in over each, so the run cannot create one; the
stand-ins of the two make names include the next name, so make in the run still reads `Makefile`.
While the run lasts, the checkout holds a placeholder of each name, one line that says what it is,
removed when the run ends; host `make` in that checkout stops with that line meanwhile, so use
another worktree until the run ends. A runner killed before then (SIGKILL, an out-of-memory kill, a power
loss) leaves them: a host `make` then stops with the placeholder's own line,
`GNUmakefile:1: *** sandbox: a sandbox run of this checkout holds this placeholder GNUmakefile while it runs; if none is running, a killed run left it: ...`. Remove
each root `GNUmakefile`, `makefile` or `conftest.py` that holds only such a line; or start the
runner directly (`python3 -I tools/sandbox/sandbox.py`, below), which removes the placeholders
that still hold their line, says so, and refuses when one was changed. Ctrl-C, SIGTERM and SIGHUP
(a closed terminal; a run started with `nohup` ignores it and goes on) stop the runner cleanly and
leave none. Every path git ignores is hidden: a directory behind an empty read-only mount, a file
behind an empty read-only file, so a run cannot read a local `.env`. The sandbox's own outputs
(`target/`, `.venv/`, Python caches, the built `_core*.so`) are the exception.

## The audit

Before the run the sandbox records what git sees and a fingerprint of every
tracked and untracked file; after it, it prints every file that changed while the sandbox ran
(the audit cannot tell whether the run or you wrote it), every new path the run left (and where a
new symbolic link out of the checkout points) and every path it cannot read, and removes the
Python caches and the built extension from the checkout. It exits 3 when a file changed, a new
path appeared outside those outputs, a path could not be read or an output could not be removed,
whatever the command's status: read `git status` and `git diff` before running anything from the
checkout. Otherwise it exits with the command's status (124 past the timeout, 130 on Ctrl-C, 143
on SIGTERM, 129 on SIGHUP, 2 when it refuses to start); Ctrl-C, SIGTERM and SIGHUP kill the
container and run the audit first.

A new path that host tools look up by name comes first in the report, with a line that says not
to run `make` or any tool in the checkout until you remove it: `GNUmakefile` and `makefile` (make
reads them before `Makefile`, so `make sandbox` itself would run them), a `*.py` at the root,
`sitecustomize.py`, `usercustomize.py`, `conftest.py`, `.envrc`, `.cargo/`, `rust-toolchain*`,
`bunfig.toml` and `.npmrc`.
Every Python that `make/sandbox.mk` starts runs isolated (`python3 -I`), so a module left in the
checkout never loads. A dirty audit is recorded in the checkout's storage, where no run can
write, and the next run refuses to start (exit 2, naming the paths) while one of them is still as
the run left it: remove or revert it, or add it with `git add` once you have reviewed it.
`make sandbox-clean` forgets the record with the rest of the checkout's storage.

## The guard

While that record names a path still as the run left it, every `make` in the
checkout refuses too, before any recipe runs, so a `make py-test` never loads a `conftest.py` the
run planted:

```text
make/common.mk:NN: *** make: a sandbox run left crates/oxedi_py/tests/x/conftest.py unreviewed; remove or revert them, or git add them once reviewed (make sandbox-clean forgets the record).  Stop.
```

Clear it the same way: remove or revert each path, or `git add` it once reviewed; or run
`make sandbox-clean`, which forgets the record. `make help` and `make sandbox-clean` still run
while the guard refuses. The guard (`tools/sandbox/guard.py`) runs once, in the top-level make;
with no record it checks that one file is absent and calls no git.

Through `make`, the status shows in make's own line (`make: *** [make/sandbox.mk:...] Error 3`) and
make exits 2. A script that tests the status calls the runner directly:
`SANDBOX_CMD="make gates" python3 -I tools/sandbox/sandbox.py --image oxedi-sandbox:<hash> --checkout .`
returns it as is (`make sandbox` prints the image tag in its first line).

## Knobs

`SANDBOX_CPUS` (default: the daemon's CPUs minus one), `SANDBOX_MEMORY` (GB; default
60 % of the daemon's memory) and `SANDBOX_TIMEOUT` (seconds; default 3600), for example
`make sandbox CMD="make gates" SANDBOX_MEMORY=8`. A run killed at the memory limit exits 137 and
says how to raise it.

## Storage

`${XDG_CACHE_HOME:-~/.cache}/oxedi-sandbox/` holds the cargo registry, the uv
cache and Bun's download cache, shared by every checkout (Bun's is mounted by the `IMAGE=viewer`
fetch only, so no run can plant a package in it), and one directory per checkout with its
`target/`, `.venv` and (for `IMAGE=viewer` runs) `.venv-docs`, `viewer/pkg` and, with a tracked
`ui/bun.lock`, `ui/node_modules` and `ui/dist`, so the sandbox never touches the ones you build on
the host.
`make sandbox-clean` removes this checkout's directory; `make sandbox-clean ALL=1` removes all of
`oxedi-sandbox/`. Both refuse while a sandbox run or a sandbox container that uses the storage runs.

## One run per checkout

A run takes a lock in its checkout's storage before it calls docker and
holds it until the audit is done; a second `make sandbox` of the same
checkout is refused with exit 2 and one line naming the first, `sandbox: another sandbox run of
this checkout is in progress (pid 4242, since 2026-11-04T10:15:00+01:00); wait for it to end, or
use another worktree`. A second `make sandbox-pr` of the same change and commit is refused the
same way with `sandbox-pr: another review of this change and commit is in progress (...); wait
for it to end`, since that lock belongs to the review, whatever worktree asks. `make sandbox-clean`
refuses with `sandbox-clean: a sandbox run of this checkout is in progress (...); wait for it to
end`, and `make sandbox-clean ALL=1` with `sandbox-clean: a sandbox run that uses <dir> is in
progress (...); wait for it to end`, for the first storage it finds in use. A
killed runner releases the lock with its process. Each worktree has its own storage and lock, so
two worktrees of the repository run at once. The same rule fits an AI agent working in the
repository: give it its own worktree and let it run project code only through `make sandbox`.

## Hosts

A rootful Docker Engine on Linux, and Docker Desktop on Linux and macOS. A rootless
daemon is refused. The base image builds for amd64 and arm64, but the arm64 leg is untested; the
viewer image is amd64 only. When the
daemon lists the gVisor runtime (`runsc`), the sandbox uses it; otherwise `runc`. The line
printed before each run names the runtime, the image and its Rust version, the limits, the
storage and the read-only, masked and hidden paths.
