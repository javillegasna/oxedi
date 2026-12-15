# CI

How the continuous integration is laid out and what each check guards. The rest of the rules a
change keeps are in the [contributor guide](https://github.com/javillegasna/oxedi/blob/master/CONTRIBUTING.md).

`ci.yml` runs six areas, each a reusable workflow (`_rust.yml`, `_python.yml`, `_duckdb.yml`,
`_docs.yml`, `_viewer.yml`, and `_lint.yml`, which lints the workflows and their scripts), only
when files that area depends on changed: a pull request is compared with its base, a push to
`master` with the previous commit. The `Changes` job runs
`tools/checks/areas.py`, the same table `make check-plan` and `make check` read; a change under `.github/` runs Rust, and a change to the composite actions in
`.github/actions/` runs every area. The Viewer area also holds the UI package (`ui/`): after the viewer's browser tests, its job
installs Bun at the version `ui/.bun-version` names, then runs `make ui-install`,
`make ui-build ui-bundle-check` and `make ui-test`, whose stories run in the same Chromium. A draft
pull request runs Rust only; the other areas start
when it is marked ready for review. A new push to a pull request cancels its running checks.

The DuckDB area also builds the extension for DuckDB-WASM (`wasm_eh`): its `wasm_eh` job reads the
Emscripten version from the `setup-emsdk` step of DuckDB's extension-ci-tools (the submodule),
installs that version and Rust with the `wasm32-unknown-emscripten` target, runs
`make duckdb-wasm`, then `make duckdb-wasm-size-check`, which fails when the gzipped extension is
more than the growth the script allows (`ALLOWED_GROWTH_PERCENT`) above the size recorded in
`crates/oxedi_duckdb/wasm-size.txt`. The same job then runs `make duckdb-wasm-test`, which reads
every fixture and sample in DuckDB-WASM in headless Chromium and compares the rows with the native
build's.

The Docs area builds that extension too, and the UI package's bundle (`make ui-site-build`), with
the `viewer-folder` composite action: its deploy dry run publishes `build/oxedi-viewer` beside the
site, as the deploy does, so a change under `ui/` runs the Docs area as well as the Viewer area.
`make docs-viewer-test` then opens the built site's viewer page in Chromium, with that folder
beside it, and loads the sample on the real engine.

`nightly.yml` runs every area on `master` each night, whatever changed, plus the DuckDB
pre-release leg (`next`), which reports and does not block. Its `pyx12-next` leg runs the pyx12
tests against the newest pyx12, also without blocking, and its summary names the installed and
the pinned versions. Run it by hand from the Actions tab
when a change needs the full set before merging.

**A pull request from a fork.** Its checks wait for the maintainer's approval before any of them
runs. No workflow keeps a token on disk: every checkout sets `persist-credentials: false`, and
the docs deploy hands its token to `git push` alone. `.github/scripts/lint.sh` runs
[zizmor](https://docs.zizmor.sh) over the workflows and composite actions, so an unpinned
action, a template injection or a stored credential fails the Workflows area. When a finding
cannot be fixed without changing what the job does, ignore it on the line it names, with the
reason after the rule: `# zizmor: ignore[github-env] why the step is safe`. The only rule
switched off for the whole repository is `self-repository`, in `.github/zizmor.yml`, with its
reason. A change to the
build, CI or dependency files (`Makefile`, `make/`, `.github/`, `tools/`, the `Cargo.toml`,
`Cargo.lock`, `pyproject.toml`, `build.rs`, `package.json`, `bun.lock` and `rust-toolchain.toml`
files and `docs/requirements.txt`) needs the code owner's review, as `.github/CODEOWNERS` says.
Dependabot refreshes the pinned actions every week and proposes a release only after it has been out for
seven days (a cooldown). It also proposes the exact pyx12 of the `contributor` group and the docs
lock in one pull request, which is where the pyx12 goldens are regenerated and read.

`CI result` is the one check to require: it fails when an area failed or was cancelled and
passes when each one passed or was not needed. Caches are written only from `master`;
pull requests read them. The checks of a push to `master` are never cancelled or replaced by
a later push.
