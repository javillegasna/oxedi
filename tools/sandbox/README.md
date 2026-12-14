# The sandbox

`make sandbox CMD="..."` runs a command over this checkout in a throwaway Docker container with no
network, and gives back what it changed as a patch. The host needs only Docker, git and Python 3;
the tools come from Nix, inside containers.

```bash
make sandbox CMD="make gates"                      # the default shell
make sandbox CMD="make viewer-test" TOOLS=viewer   # adds Node, Bun, the wasm tools and Chromium
make sandbox CMD="..." TOOLS=wasm                  # adds Emscripten and wasm32-unknown-emscripten
make sandbox-check                                 # one ok line per isolation property
make sandbox-pr PR=251 [TARGET="make py-test"]     # a pull request, from a clone in the storage
make sandbox-clean [ALL=1]                         # this checkout's storage, or all of it and /nix
```

Docker is called with the caller's environment: set `DOCKER_HOST` to choose the daemon.

## The tools

`flake.nix` at the root holds three dev shells on one nixpkgs revision. Rust comes from
rust-overlay at the channel and components `rust-toolchain.toml` names, so a Rust bump edits that
file only; every other tool follows the nixpkgs revision of `flake.lock`. The flake sits at the
root because it reads `rust-toolchain.toml` by its relative path, and so that a person with Nix
gets the same shell with `nix develop`.

Nix runs only in the `nixos/nix` image, with its store in the Docker volume `oxedi-sandbox-nix`.
It writes the shell's environment (`nix print-dev-env`) to the storage, once per content of
`flake.nix`, `flake.lock` and `rust-toolchain.toml`. The environment is shared by every daemon but
its tools are in one daemon's volume, so its first line records the daemon that built it, and a run
under another daemon stops before the fetch, naming both: run under the daemon that built it, or
delete the file so that this daemon builds its own. Both phases run in a plain Ubuntu image with
that volume read-only at `/nix` and the environment sourced. Both images are pinned by digest in
`docker.py`.

## A run

1. **Prune**: other checkouts' storage unused for `SANDBOX_PRUNE_DAYS` (default 7) days, or
   whose worktree no longer exists and that holds no patch, and old clones and shell environments.
   Only inside the store; a link is removed, never followed. The host must run Docker rootful, as
   your own user, on amd64.
2. **Fetch**, with the network and the checkout read-only at `/src`, running no code of the
   checkout (`fetch.sh`): `cargo fetch --locked`, the venvs from wheels only with uv, and for
   `TOOLS=viewer` the docs venv and `ui/` with `bun install --frozen-lockfile --ignore-scripts`.
   It names each command before running it, so a failure says that command's causes.
3. **Run**, with `--network none`, the host's uid, no capabilities, no new privileges, a read-only
   root, tmpfs `/tmp` and `/work`, and limits on processes, memory and CPUs (`inside.sh`): it copies
   the tracked files (those of checked-out submodules included) and untracked non-ignored files
   from `/src` to `/work`, runs the command there, then writes every change to those files, and
   every new non-ignored file, as a patch. The checkout itself is never written, but the run can
   read all of it at `/src`, ignored files included: keep secrets out of the checkout.

The patch is printed with the line that applies it: `git -C <checkout> apply <patch>`. Each run's
patch keeps a name of its own (`out/change-<time>.patch`) and is never deleted by a later run,
which names the earlier ones: it copies the checkout without them, so apply or delete them first.
When the run ends before recording its changes (timeout, Ctrl-C, out of memory), it says that
nothing came back, never that nothing changed. A second
run of the same checkout while one runs is refused. No host secret, home directory or variable
other than the ones the phase sets reaches a container.

| Variable | Default |
|---|---|
| `SANDBOX_CPUS` | half the daemon's CPUs |
| `SANDBOX_MEMORY` | 60 % of the daemon's memory, in GB |
| `SANDBOX_TIMEOUT` | 3600 seconds; the run is killed and exits 124 |
| `SANDBOX_PRUNE_DAYS` | 7 |

## Storage

`${XDG_CACHE_HOME:-~/.cache}/oxedi-sandbox/` holds the shared download caches (cargo, uv, bun) and
shell environments under `shared/`, one folder per checkout under `checkouts/` (its `target`,
venvs, `node_modules`, the `build` where the wasm shell leaves the DuckDB extension and the
viewer shell's browser test reads it, the patch and the worktree's path) and the pull request clones under `prs/`.
`sandbox.py kept --root DIR` prints where DIR's `build` is kept, which `make ui-try` and
`make ui-storybook-serve` serve from.

## Reviewing a pull request

`make sandbox-pr PR=N` clones this checkout into the storage with git isolated from the host's
configuration (no global or system config, no hooks), fetches `pull/N/head` from `origin` and runs
`TARGET` (default `make gates`) over the clone with storage of its own. The tools and the scripts
are this checkout's, never the pull request's.

## The code

`sandbox.py` is the entry point and the flow; `settings.py` reads what the run is asked for and
its limits; `store.py` knows the storage's paths; `prune.py` removes storage; `lock.py` holds one
run per checkout; `checkout.py` asks the host's git for the files and makes the clone; `plan.py`
places everything in the containers; `docker.py` is the only module that calls Docker; `shellenv.py`
checks which daemon built a shell's environment; `failure.py` holds what a failed fetch command
means; `errors.py` holds the one error. `tests/run.sh` runs their tests with a fake `docker`.
