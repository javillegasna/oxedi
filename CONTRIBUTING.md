# Contributing

Thank you for helping. This page says how to start, how to test fast, the rules every change
keeps, and how to send it. [ARCHITECTURE.md](ARCHITECTURE.md) explains how the code is laid out.

```mermaid
flowchart LR
  issue["Issue: comment first<br/>(a good first issue has Pointers)"]
  branch["Branch from master"]
  loop["Fast loop"]
  gates["make gates<br/>(plus make py-test when crates/oxedi_py changed)"]
  pr["Pull request: Intent, Verification, 400 added lines,<br/>CHANGELOG line for a change users can see"]
  ci["CI result"]
  merge["The maintainer merges"]
  issue --> branch --> loop --> gates --> pr --> ci --> merge
  classDef step fill:#dbeafe,stroke:#1d4ed8,color:#111
  classDef end_ fill:#dcfce7,stroke:#15803d,color:#111
  class issue,branch,loop,gates,pr,ci step
  class merge end_
```

Each step has its section: [Good first issues](#good-first-issues), [the fast loop](#the-fast-loop),
[Pull requests](#pull-requests) and [CI](#ci).

## Start here

1. Read [ARCHITECTURE.md](ARCHITECTURE.md): the pipelines, where to change what, and the
   glossary of internal names.
2. Install the tools (see [Setup](#setup)), then run `make venv && make gates`. When it passes,
   your machine builds the Rust workspace and passes the commit gates. The Python, SQL and
   viewer checks are separate targets (`make py-test`, `make test_release`, `make viewer-test`).
3. While you work, run only the tests you need: see [the fast loop](#the-fast-loop).

## Setup

Prerequisites: [rustup](https://rustup.rs), Python 3.11 or later, and
[uv](https://docs.astral.sh/uv/). `make venv` creates `.venv` with maturin and the test tools.

The Rust version lives in one place: the `channel` of `rust-toolchain.toml`, an exact `X.Y.Z`
with clippy and rustfmt. rustup installs it on the first `cargo` command in the checkout.

CI and the sandbox's `flake.nix` read the version from that file, so clippy and fmt give the same
result on your machine, in CI and in the sandbox. Nothing else names the version, so a bump edits
only that line of `rust-toolchain.toml`, in a pull request of its own.

```bash
make help       # list every target, grouped by area (the targets live in make/*.mk)
make venv       # create .venv with the dev tools
make py-dev     # build the extension into .venv (debug)
make gates      # format, clippy (benches included), Rust tests, docs
make py-test    # build and run the Python test suite
make dist       # build the sdist and the release wheel into target/wheels
make smoke      # install the built wheel in a clean venv and run the suite
make stubs      # regenerate the native module's type stub (CI fails on drift)
make stubtest   # check the stub against the built module and the public API
```

`make stubs` links the libpython of `.venv` (or of `python3` without it), so that Python must
have a shared libpython: uv's Pythons, distribution and Homebrew packages and framework builds
do; a static pyenv build does not.

## The fast loop

`make gates` runs every check. While you work, run only the part you touch:

| What | Command | Warm time |
|---|---|---|
| One core module | `cargo test -p oxedi_core --lib engine::` | under 1 s |
| One integration suite | `cargo test -p oxedi_core --test project_golden` | 2 s |
| One test by name | `cargo test -p oxedi_core --test write_findings a_value_holding_a_delimiter` | 1 s |
| The DuckDB crate (Rust) | `cargo test -p oxedi_duckdb` | 5 s |
| One Python test | `make py-dev && .venv/bin/pytest crates/oxedi_py/tests/test_spec.py -k version` | 5 s |
| The SQL tests | `make release && make test_release` | 40 s |
| The viewer's unit checks | `make viewer-units` | under 1 s |
| The UI package | `make sandbox CMD="make ui-build ui-bundle-check ui-test" TOOLS=viewer` | a few minutes |
| Before pushing | `make gates`, plus `make py-test` when `crates/oxedi_py` changed | a few minutes |

Before pushing, `make check-plan` prints the checks your change needs, area by area, and
`make check` runs them, stopping at the first failure. The areas, the paths each one depends on
and their commands live in `tools/checks/areas.py`, which CI's `Changes` job reads too.

Times are for a machine that has built once. Some notes:

- `--lib <path>` filters the core's unit tests by module path (`engine::`, `project::`,
  `write::`); `--test <name>` runs one file of `crates/oxedi_core/tests/`. The suites are listed
  in [crates/oxedi_core/tests/README.md](crates/oxedi_core/tests/README.md).
- The first `cargo test -p …` after a workspace build compiles the crate again, once (about a
  minute), because a single package builds with fewer features than the workspace.
- `crates/oxedi_py` has no Rust tests (`test = false`): its tests are pytest, and `make py-dev`
  builds the extension first.
- `make py-dev` always installs into the checkout's own `.venv`, whatever virtual environment is
  active in your shell. Set `OXEDI_VENV=/path` to use another (a relative path is taken from the
  repository root).
- The SQL tests need the DuckDB tools once: `git submodule update --init && make configure_ci`.
  See [DuckDB extension](#duckdb-extension).

## Code conventions

Each rule comes with an example from the code. The rules, grouped:

```mermaid
flowchart TB
  subgraph input["Input"]
    r1["Lossless"]
    r2["No panics on input"]
    r3["Null safety first"]
  end
  subgraph errors["Errors"]
    r4["Errors explain themselves"]
  end
  subgraph structure["Structure"]
    r5["The structure is data"]
    r6["The core stays sans-IO"]
    r7["A binding imports only the door"]
    r8["Dependencies between modules are written down"]
  end
  subgraph shape["Code shape"]
    r9["Comments explain the implementation"]
    r10["One folder per module"]
    r11["Files stay small"]
    r12["Positions say their base"]
    r13["One name per concept"]
    r14["A rename moves the map too"]
  end
  subgraph branch["Branch"]
    r15["The head of a branch passes the gates"]
  end
  classDef rule fill:#dbeafe,stroke:#1d4ed8,color:#111
  class r1,r2,r3,r4,r5,r6,r7,r8,r9,r10,r11,r12,r13,r14,r15 rule
```

Three of the rules are enforced by the architecture test. It reads every path in the core's files
outside `lib.rs` and the tests, every `oxedi_core` path of a binding and every `impl Display` or
`render_*` function outside `problem/`, and fails like this:

```mermaid
flowchart LR
  use["A use in a core file"] --> row{"Does the row of its module in<br/>tests/architecture/table.rs allow it?"}
  row -- no --> v1["The violation line"]
  path["A path in a binding"] --> door{"Does it start with<br/>oxedi_core::api?"}
  door -- no --> v2["The door line"]
  disp["An impl Display or a render_* fn outside problem/"] --> where{"Listed in NOTATION or RENDERERS?"}
  where -- yes --> ok["Allowed, with its reason"]
  where -- no --> v3["Refused"]
  classDef check fill:#fef9c3,stroke:#a16207,color:#111
  classDef fail fill:#fee2e2,stroke:#b91c1c,color:#111
  classDef pass fill:#dcfce7,stroke:#15803d,color:#111
  class row,door,where check
  class v1,v2,v3 fail
  class ok pass
```

**Lossless.** Every input byte lands in exactly one segment's `raw`. Input the code does not
understand is data, an event or a diagnostic, never dropped. A segment no loop holds stays in the
document, as `Event::Unmatched` and a `Rule::UnknownSegment` diagnostic. From
`crates/oxedi_core/src/tokenizer/tests.rs`:

```rust
assert_eq!(segments[1].raw, b"\r\nSE*2*1~"); // the line break before SE is kept
assert_eq!(concat_raw(&segments), input);    // every raw, joined, is the input
```

**No panics on input.** No `unwrap`, `expect`, `panic!` or indexing that can fail on input
data in `src/`. Return an error, report a diagnostic, or skip with a reason. Indexing with ids
the code itself created (`LoopId`, `NodeId`) is fine.

The only exception is the built-in specs (`Spec::builtin_835`, `Spec::builtin_835_4010`) and the
registry that loads them (`Builtin::all`), which `expect` because a test proves they load. From
`crates/oxedi_core/src/write/writer.rs`:

```rust
let Some(table) = data.get(reason.table) else { continue; };
```

**Null safety first.** A default is a typed value and an absence is a type; no `None`/null
sentinel or untyped value in an API, and conversions are checked.

A reader then sees the default in the signature, and a value that does not fit is refused with
the reason instead of truncated, wrapped or replaced. When brevity competes with this rule, the
rule wins. From `crates/oxedi_py/python/oxedi/_core.pyi`:

```python
def builtin(version: Version = Version.V5010) -> Spec: ...
def all() -> builtins.list[Version]: ...
```

**Errors explain themselves.** Every error and diagnostic names the rule that failed, where it
failed and the offending value. The layers raise the values; the text is written only in
`crates/oxedi_core/src/problem/`, one file per family, and the architecture test refuses an
`impl Display` of a problem anywhere else.

"Where" is the loop and key as written for a spec, and the segment index, byte range, element and
component position and loop path for a file. Each variant has one test of its full `Display`
text.

`Display` reads well on its own and prints any inner error in full. `source()` returns the inner
error only when `Display` does not print it, and one test per error type pins which (for example
`no_spec_error_chains_its_source` in `crates/oxedi_core/src/spec_load/tests/display.rs`). From
`crates/oxedi_core/src/diagnostic/tests.rs`:

```text
SNIP 1 · segment "XX" is not part of the structure: no open loop holds it and it opens no loop · segment #7 · at interchange#1/group#1/transaction#1/1000A#1 · datum "XX"
```

**The structure is data.** No code in the core is specific to the 835: the spec JSON holds
the structure. The Rust bindings (`crates/oxedi_py/src`, `crates/oxedi_duckdb/src`,
`crates/oxedi_wasm/src`) and the viewer never name an 835 segment; they ask the core. From
`crates/oxedi_wasm/src/view/mod.rs`:

```rust
let (reading, tree) = read_tree(bytes, options).map_err(|err| err.to_string())?;
let spec = reading.spec.spec();
```

**The core stays sans-IO.** `oxedi_core`'s `[dependencies]` are `serde`, `serde_json`,
`serde_path_to_error`, `hmac` and `sha2`. Nothing that does I/O, uses threads or needs a runtime.
Open an issue before adding any dependency to the core. The Python binding holds the only `pyo3`
and `arrow-*` dependencies, and every binding delegates the work to the core.

**Comments explain the implementation, nothing else.** Comments and doc comments say what the
code does and why (an invariant, a non-obvious offset, the reason for a choice), or hold a `TODO`
that names the work left.

No history ("added in", "used to"), no reference to an issue, a pull request, a review finding or
a plan, no internal codes, and no pointer to a Markdown document. From
`crates/oxedi_core/src/process/mod.rs`:

```rust
// One segment buffer for the whole pass: each segment is parsed into the
// previous one's element and composite vectors.
```

**One folder per module.** A module of a crate is a folder `x/mod.rs`; its parts are files in
that folder, and its tests live in `x/tests.rs` or `x/tests/<topic>.rs`. Clippy's
`self_named_module_files` lint rejects `x.rs` next to `x/`.

A folder's `mod.rs` re-exports and lists what each file holds (see
`crates/oxedi_core/src/write/mod.rs`). The Python binding's `crates/oxedi_py/src/` is the
exception: its modules are leaves tested from pytest, so each is one file.

**Dependencies between modules are written down.** `crates/oxedi_core/tests/architecture/table.rs`
lists the modules each core module may use, and the architecture test fails on a use the list does
not allow, on an entry no file uses and on a cycle. A new dependency changes the list in the same
commit.

The test reads a dependency from the path that names it, so a path to another module names that
module (`crate::frame::find_unescaped`), never an item written directly after `crate::`
(`crate::Segment`), a glob of the crate root (`crate::*`) or a `super::` chain that leaves the
file's module (`super::spec::Spec` in `engine/mod.rs`); the test refuses each of those and says
what to write instead.

A call to an item another module writes on a type, listed in the test's `SHORTCUTS`
(`Spec::from_json`, `Spec::builtin_835`), is a use of that module (`spec_load`). If the row of
`element` did not list `frame`, the test would print, for line 8 of
`crates/oxedi_core/src/element/mod.rs`:

```text
element uses frame, which the table does not allow · element/mod.rs:8 · crate::frame::find_unescaped · remove the use, or add "frame" to the row of element in tests/architecture/table.rs when the design allows it
```

**A binding imports only the door.** Every `oxedi_core` path in `crates/oxedi_py/src`,
`crates/oxedi_duckdb/src` and `crates/oxedi_wasm/src`, tests included, starts with
`oxedi_core::api`; the architecture test fails on any other path, on an alias of the crate and on
a glob, and no core module's row lists `api` among its uses.

A binding that needs a core item adds it to `api/mod.rs` in the same commit. For
`use oxedi_core::Processor;` on line 4 of `crates/oxedi_wasm/src/view/mod.rs`, the test would
print:

```text
oxedi_wasm reaches the core outside the api door · crates/oxedi_wasm/src/view/mod.rs:4 · oxedi_core::Processor · import it from oxedi_core::api, or add it to the door when a binding needs it
```

**Files stay small.** About 400 lines of code per file, tests excluded. A longer file needs a
reason it is one coherent piece.

**Positions say their base.** Element, component and loop ordinal are 1-based; a segment index
and a table row are 0-based. A new field says which in its doc comment. From
`crates/oxedi_core/src/diagnostic/mod.rs`:

```rust
/// 1-based element position inside the segment, when the diagnostic is about one.
pub element: Option<usize>,
```

**One name per concept.** A binding type that mirrors a core type is `Py<Core>` in Python
(`PyDiagnostic`) and `<Core>View` in the viewer (`DiagnosticView`, `DelimitersView`). Do not
reuse a core type's name for a different shape.

In prose, a "diagnostic" is a reading result, a "finding" a writing or external-validator result
and a "refusal" why a spec cannot be written; "problem" names any of them (`Problem`).

**A rename moves the map too.** A change that renames a public core item or moves a module
updates [ARCHITECTURE.md](ARCHITECTURE.md) and `crates/oxedi_core/tests/public_paths.rs` (which
names every public path) in the same commit.

**The head of a branch passes the gates.** An intermediate commit of the same branch need not;
CI runs the same commands on the head:

```bash
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo fmt --all -- --check
cargo bench --workspace --no-run --locked
```

`make gates` runs the first three plus rustdoc with warnings as errors, `make readme-py-check` and
`make deps-check` (no development dependency in a published crate or in the wheel's
`Requires-Dist`; the allowed lists are in `tools/deps/deps.py`). Locally, clippy checks that the
benches compile; CI builds them, and `make bench-check` does it by hand.

## Tests and test data

```mermaid
flowchart LR
  fixtures["Fixtures and samples<br/>(never edited)"] --> suites["Suites: engine_golden, project_golden<br/>and the Python pyx12 tests"]
  suites --> goldens["Goldens"]
  specs["spec_golden compiles the built-in specs"] --> goldens
  update["UPDATE_GOLDEN=1"] --> regen["Regenerate"] --> read["Read the diff"]
  regen --> goldens
  lists["Lists in common/mod.rs"] -.-> fixtures
  checks["file_lists.rs and test_file_lists.py"] -->|"fail when a file is missing"| lists
  classDef data fill:#dbeafe,stroke:#1d4ed8,color:#111
  classDef step fill:#dcfce7,stroke:#15803d,color:#111
  class fixtures,suites,specs,goldens,lists data
  class update,regen,read,checks step
```

Test data comes in three kinds, all under `crates/oxedi_core/tests/` (the pyx12 goldens are
under `crates/oxedi_py/tests/golden/pyx12/`):

- **Fixtures** (`fixtures/`): small synthetic files. Never edited.
- **Samples** (`samples/`): real payer files, anonymized before they entered the repository.
  Never edited. The originals and the key that re-identifies them live outside the repository
  and are never committed.
- **Goldens** (`golden/`): generated expected output. Regenerate them, then read the diff:

  ```bash
  UPDATE_GOLDEN=1 cargo test -p oxedi_core --test engine_golden    # events per file
  UPDATE_GOLDEN=1 cargo test -p oxedi_core --test project_golden   # tables and diagnostics
  UPDATE_GOLDEN=1 cargo test -p oxedi_core --test spec_golden       # compiled built-in specs
  make sandbox CMD="UPDATE_GOLDEN=1 make py-test"                   # pyx12 findings per file (Python suite)
  ```

A new fixture or sample goes in the lists of `crates/oxedi_core/tests/common/mod.rs`
(`FIXTURES`, `SAMPLES`). `tests/file_lists.rs` and the Python `test_file_lists.py` fail when a
file is missing from them. [crates/oxedi_core/tests/README.md](crates/oxedi_core/tests/README.md)
maps every suite to what it pins.

**Never attach a real 835 to an issue or a pull request.** It holds patient data (names, member
ids, claim numbers, service dates). Instead:

- share masked output: parse with `oxedi.Mask` (see
  [Sharing data without patient information](docs/python/without-patient-data.md)) and share
  the tables or the diagnostics. The mask hides only those: never share `result.document`,
  whose every `Segment` keeps the original bytes. In the viewer, the mask switch masks the
  tables, the diagnostics and the CSV export; its Text and Loops views still show the original
  file;
- or cut the file down to the few segments that show the problem and replace every name, id
  and date by hand.

## Pull requests

- Branch from `master`. A pull request holds one change and adds at most 400 lines (deletions do
  not count; tests included, generated goldens and stubs excluded); split a larger change into
  pull requests that each stand on their own.
- The body has two sections. **Intent**: what the change is for and why. **Verification**: how
  you checked it (the commands you ran, a golden diff you read). Do not list the diff; reviewers
  read it.
- Run `make gates` before pushing, and `make py-test` when `crates/oxedi_py` changed. CI runs
  only the areas your change touches; see [CI](#ci).
- A change users can see adds a line under `[Unreleased]` in `CHANGELOG.md` (or
  `crates/oxedi_duckdb/CHANGELOG.md` for the extension).
- The maintainer merges.

## Good first issues

Issues labelled `good first issue` have a **Pointers** section: where the code lives, which test
pins it and how to check it. Comment on the issue before starting, so two people do not take
the same one.

## DuckDB extension

From the repository root (Rust, Python 3 and the `extension-ci-tools` submodule are needed):

```bash
git submodule update --init
make configure_ci          # test venv, platform and version (the crate's, as v<version>)
make release               # build/release/extension/oxedi/oxedi.duckdb_extension
make test_release          # SQLLogicTest files in crates/oxedi_duckdb/test/sql
make duckdb-oracle         # read_835 against oxedi.parse_file, row by row
```

Load a local build with `duckdb -unsigned` and
`LOAD 'build/release/extension/oxedi/oxedi.duckdb_extension';`. `description.yml` in
`crates/oxedi_duckdb` is the descriptor for the community repository.

The build for DuckDB-WASM runs in the sandbox's wasm shell, which brings Emscripten and the
`wasm32-unknown-emscripten` target; the extension lands in `build/wasm_eh/extension/oxedi/`, which
the sandbox keeps in its storage:

```bash
make sandbox CMD="make duckdb-wasm" TOOLS=wasm                # oxedi.duckdb_extension.wasm
make sandbox CMD="make duckdb-wasm-size-check" TOOLS=wasm     # gzipped size against wasm-size.txt
make sandbox CMD="make duckdb-wasm-test" TOOLS=viewer         # DuckDB-WASM's rows against the native build's
```

`make duckdb-wasm-test` loads that build in DuckDB-WASM in headless Chromium, under the viewer's
policy and with no request leaving the origin, and compares every table of every fixture and
sample, a masked read, a `COPY` and a pattern's refusal with `crates/oxedi_duckdb/test/wasm/golden.json`,
the native rows that `make duckdb-oracle` checks and `UPDATE_GOLDEN=1 make duckdb-oracle` writes.

`make duckdb-wasm` first checks that `emcc` is the Emscripten version DuckDB's extension-ci-tools
pin. The size check fails when the gzipped extension is more than `ALLOWED_GROWTH_PERCENT` of
`crates/oxedi_duckdb/scripts/duckdb_wasm.py` above the size in `crates/oxedi_duckdb/wasm-size.txt`;
when the growth is wanted, `make duckdb-wasm-size-record` (in the sandbox too) writes the new size, to commit with the change.

## Browser viewer

The viewer (`viewer/`) is a static page that runs the core as WebAssembly (`crates/oxedi_wasm`,
an internal binding with no public API). It has no JavaScript build step: `make wasm` builds the
module and generates `viewer/pkg/` (git-ignored).

```mermaid
flowchart LR
  wasm["crates/oxedi_wasm"] -->|"make wasm"| pkg["viewer/pkg/"]
  pkg --> page["viewer/ page"]
  classDef src fill:#dbeafe,stroke:#1d4ed8,color:#111
  classDef out fill:#dcfce7,stroke:#15803d,color:#111
  class wasm src
  class pkg,page out
```

```bash
make wasm              # build the module into viewer/pkg
make wasm-size-check   # fail if the gzipped module is over 250,000 bytes
make viewer-serve      # build, then serve at http://127.0.0.1:8001
make viewer-test       # unit checks (node), the oracle against oxedi.parse, the browser tests
```

Tools: the `wasm32-unknown-unknown` Rust target (`make wasm` adds it), the `wasm-bindgen` CLI at
exactly the version `make wasm-bindgen-version` prints (from `Cargo.lock`), `wasm-opt` from
binaryen (CI uses release 133), Node 24 for the oracle and unit checks, and Chromium for the
browser tests.

`crates/oxedi_wasm/scripts/install_tools.sh` installs the two prebuilt tools with pinned
checksums; CI and the deploy use it. Bumping the crate's `wasm-bindgen` pin means bumping the
version and checksum in that script.

The browser tests run in the docs environment (`make docs-venv`); install the browser once with
`.venv-docs/bin/playwright install chromium`. To run the viewer checks without installing any of
these tools, use the sandbox's viewer shell:
`make sandbox CMD="make viewer-test" TOOLS=viewer` (see [Sandbox](#sandbox)).

The page's Content-Security-Policy forbids network connections, so it loads the module from
generated ES modules instead of fetching it. Do not add a request, a font or a script from
another origin.

## UI package (`@oxedi/ui`)

`ui/` is the embeddable viewer: a Lit and TypeScript package whose `<oxedi-viewer>` element runs
the engine as DuckDB-WASM with the oxedi extension, from the same-origin folder its `engine-base`
attribute names (below). Its build is one self-contained `dist/oxedi-viewer.js`, with its type declarations and a custom
elements manifest; its stories run as browser tests, accessibility checks included. It supports
the browsers with CSS `light-dark()` (Chrome and Edge 123, Firefox 120, Safari 17.5), the CSS target
`ui/browsers.ts` gives every build of `ui/`, so the tokens follow each element's `color-scheme`.

A component `ox-name` lives in `ui/src/components/ox-name/`: `ox-name.ts` holds the class, the guarded
`customElements.define` and its `HTMLElementTagNameMap` entry; `ox-name.css` holds its styles (only
`--ox-*` tokens from `ui/src/tokens.css`), which the class loads with
`import styles from './ox-name.css?inline'` and `static override styles = unsafeCSS(styles)`;
`ox-name.stories.ts` holds its stories and their `play` tests. Adding
one takes one shared line, `export * from './components/ox-name/ox-name.ts';` in `ui/src/index.ts`;
the manifest analyses every component folder. A comment in a component says only what the code
cannot (a reason, an invariant, a browser behaviour), in two lines at most; the class's doc block is
one line plus its manifest tags (`@slot`, `@csspart`, `@fires`). A story with `parameters: { themes: 'both' }` renders
in the light and dark themes side by side, so its accessibility check covers both; the Storybook
toolbar's Theme control renders any story in light, dark or side by side. An embedded element
follows the `color-scheme` of its page, and `data-theme="light"` or `"dark"` on it or on an
ancestor forces one.

A part of the viewer, such as its title bar or its intake, lives in
`ui/src/oxedi-viewer/components/<part>/` as `<part>.ts` and `<part>.css`: a pure function from data
and callbacks to a Lit template, with its own styles and no state. It may import the viewer's data
files (`view.ts`, `selection.ts`, `frame-data.ts`, `sample.ts`, `mask-switch.ts`),
`ui/src/components/` and `engine/index.ts`, never the host element, and only `frame` imports other
parts and the views table. A part that proves generic moves to `ui/src/components/ox-name/` as a
component.

A view of the loaded file, such as the Text view, is a custom element in
`ui/src/oxedi-viewer/views/<view>/`, with its styles, its stories and the state it alone needs. Its
input is the loaded file, one object per load, and the selection; a new object is a new file or
mask, and the view starts its state again from it. It announces a choice as a bubbling
`oxedi-select` event, which the host turns into the selection. It may import what a part may
import and what views share (`ui/src/oxedi-viewer/segment-pages/`, the segments read so far a page
at a time, which uses only the engine's door), never the host element, a part or another view. The frame renders a tab
per row of `views/index.ts` and knows the data of no view: a row is the view's id, label, the
count its tab derives from the facts, and how its element renders for the loaded file, the
selection, the file's facts (the side panel's template, which every view is handed and places
or leaves out) and the `ViewMemory` the host keeps per open file, where a view keeps text a mask
change must not lose (the SQL view's statement); a view not built yet is a row made by `notBuilt` with its one sentence. Adding a view is its folder and one row. A view's stories render its element over
`loadedFileOf` (the in-memory repository) and the canned files of `.storybook/files.ts`; the
viewer's stories keep the element's own states. The architecture test's table has a row per part
and per view.

Feature flags let code merge before it reaches a user. They live in `ui/src/flags.json`, a flag
name and `true` or `false`, and are read when the package is built, never at run time: the build
turns each into a constant `__OXEDI_FLAG__.<name in camel case>` (`ui/build-flags.ts`), so the
code behind a flag that is off is not in the bundle, which `make ui-bundle-check` holds for a
view by its tag `oxedi-<flag>`. A view is gated one way: its row in `views/index.ts` is
`__OXEDI_FLAG__.<name> ? ITS_ROW : its not-built row`, and nothing else reads the flag; the view
defines its element on first use and keeps work out of its module's load, so the bundler can
leave it out. Its own stories and tests mount it directly, so nothing but
the bundle changes when the flag flips. A test fails on a flag nobody reads, and a flag is removed
in the pull request that turns its feature on for good.

The engine the viewer queries lives in `ui/src/engine/`, one folder per role, each with an
`index.ts` that re-exports it and tests beside their files:

| Folder | Holds | May use |
|---|---|---|
| `ports/` | the `Queries`, `FileRegistry` and `FileTables` contracts, and the `FileRepository` a loaded file is read through, with its types | nothing |
| `machine/` | the generic runner of state machines | nothing |
| `duckdb/` | the DuckDB-WASM adapter, its boot and lifecycle; the only importer of `@duckdb/duckdb-wasm` and `apache-arrow` | ports, machine |
| `memory/` | the in-memory adapters for tests and stories | ports |
| `file/` | the loaded file: mask, its tables, the queries over them, state machine, session | ports, machine (its tests also memory) |

A load reads the file into engine tables once, under the current mask, and every view queries
those tables. Each table is one module of `file/tables/`, which owns its fixed name, the
`read_835` table it is built from, whether a refusal fails the load or leaves its count
unavailable, and its reads. `file/sql-tables.ts` is the facade that builds them in turn and drops
the ones it built. They are temporary tables of the viewer's connection, read as `temp.<name>`; a
changed mask builds them again and closing the file drops them. A new table is a module there and
a line in the facade; a new read of it is a method on the `FileRepository` port, its answer in the
in-memory `FixedTables`, and the data of the stories' files in `.storybook/files.ts`.

A person's own SQL runs on a second connection of the same database and builds nothing: every table
`read_835` gives for the file is a temporary view there under its plain name (`file/query-views.ts`),
so each statement reads the file. The views write the handle and the mask's key as checked literals
(`file/literals.ts`), and a new build or closing the file drops them.

Views import the engine only from `engine/index.ts`; the root files of the host element's module,
`ui/src/oxedi-viewer/`, may also import `engine/host.ts`, and its parts may not.
`ui/src/engine/architecture.test.ts` holds this table, and the parts' rows, as data and fails, with
what to do, on an import it does not allow, an unused entry or a cycle.

Only the lockfile is written on the host: after a change to `ui/package.json`, run
`bun install --lockfile-only` in `ui/`, with the Bun version `ui/.bun-version` names, and track
`ui/bun.lock` with `git add`. That file is the one place Bun's version is written: CI installs it,
and every `ui-*` target that runs Bun fails when the `bun` on the PATH differs from it, naming both
versions. It is the sandbox's viewer shell's version, so when an update of the shell moves Bun,
the sandbox run says so and `ui/.bun-version` is edited to match.

The package's `playwright` stays at the version of the `playwright` pin in `docs/requirements.txt`,
so one Chromium serves the viewer's browser tests and the stories: Dependabot proposes neither, and
both pins are bumped by hand, together.

Everything else runs in the sandbox's viewer shell (see [Sandbox](#sandbox)), where the fetch phase
has installed `ui/node_modules`; on a machine with the tools, `make ui-install` does that install:

```bash
make sandbox CMD="make ui-build ui-bundle-check" TOOLS=viewer   # dist/oxedi-viewer.js and its limits
make sandbox CMD="make ui-test" TOOLS=viewer                     # the stories in Chromium
make sandbox CMD="make ui-storybook" TOOLS=viewer               # the catalog in build/ui-storybook
```

`ui-bundle-check` fails when `dist/oxedi-viewer.js` is missing, when `dist/` holds another `.js`
file beside it, when the bundle lowers `light-dark()` (`--lightningcss-`), when it names a network
API (`fetch(`, `XMLHttpRequest`, `WebSocket`, `sendBeacon`) or when it is over 409,600 bytes gzipped
(`UI_BUNDLE_LIMIT` in `make/ui.mk`). `ui-storybook` fails when the built file holding the tokens
lowers `light-dark()`.

`ui/src/engine/` runs DuckDB-WASM with the oxedi extension, with no DOM. Views import only
`index.ts`: the contracts, the repository a loaded file is read through and its types, and the
in-memory adapters for tests and stories; no SQL constant or build function leaves the engine. The
element's `makePorts` seam gives `{ files, lifecycle, tables }` and defaults to `duckDbPorts`
(`ui/src/oxedi-viewer/duckdb-ports.ts`), which builds the `DuckDbEngine` and the SQL tables over it
from `host.ts`; the stories give `FixedTables`, which answers each build with the facts and
segments they hold. Only the host element's root files reach the SQL implementation, through
`host.ts`; views and parts read a loaded file only through its `FileRepository`. The host page names one same-origin folder, `engine-base`, and serves under
it, exactly:

| Path under `engine-base` | File |
|---|---|
| `duckdb/duckdb-browser-base.worker.js` | from `@duckdb/duckdb-wasm`'s `dist/` |
| `duckdb/duckdb-base.wasm` | from `@duckdb/duckdb-wasm`'s `dist/`, as `application/wasm` |
| `extensions/<DuckDB version>/wasm_eh/oxedi.duckdb_extension.wasm` | the extension `make duckdb-wasm` builds, as `application/wasm`; the version is the one DuckDB-WASM reports (today `v2.0.1`), not the `v1.5.6` the extension is built for |

`ui/engine-files.ts` serves that layout under `/engine/` in the tests and in Storybook, and copies
it into the static catalog. `make sandbox CMD="make ui-engine-test" TOOLS=viewer` boots the engine
in Chromium; it needs the extension, which a new worktree builds once with
`make sandbox CMD="make duckdb-wasm" TOOLS=wasm`. `ui-test` runs without it.

To try the element or read the story catalog in a browser, build it in the sandbox, then serve it
from the host (the sandbox opens no port): the trial page at `http://127.0.0.1:8002/`, the catalog
at `http://127.0.0.1:6006/`. The catalog's stories run on in-memory ports; it copies the extension
only when `make duckdb-wasm` built it first, which a file of your own opened on the real engine
needs.

```bash
make sandbox CMD="make duckdb-wasm" TOOLS=wasm          # once per worktree: the extension
make sandbox CMD="make ui-try-build" TOOLS=viewer       # the page, the bundle and the engine
make ui-try                                             # serves them at http://127.0.0.1:8002/
make sandbox CMD="make ui-storybook" TOOLS=viewer       # the story catalog
make ui-storybook-serve                                 # serves it at http://127.0.0.1:6006/
```

`make ui-tokens-check` runs `tools/tokens/check_tokens.py` on `ui/src/tokens.css` and fails when a
colour pair is under its WCAG contrast minimum; it needs neither Bun nor the engine, so it runs on
the host too.

`ui/dist` is git-ignored, so it stays in the run's throwaway copy; the sandbox keeps
`ui/node_modules` and `build/` between runs, which is where `ui-try-build` writes its page and
`ui-storybook` its catalog.

`make sandbox CMD="make ui-site-build" TOOLS=viewer` assembles `build/oxedi-viewer`: the bundle and,
under `engine/`, the engine's files, with no page. `ui/assemble.ts` writes that folder and the trial
page's, so both hold the same layout. The documentation site publishes it and its page
`docs/start/viewer.md` mounts the element from it; see
[docs/contributing/docs-site.md](docs/contributing/docs-site.md).

## Documentation

`README.md` is for GitHub and links to the guides under `docs/` with relative links.
`crates/oxedi_py/README.md` is the PyPI page and has the same content with absolute
`https://github.com/javillegasna/oxedi/blob/master/...` links, because relative links break on
PyPI.

Change the root `README.md` and regenerate the other with `make readme-py`; `make gates` and CI
run `make readme-py-check`, which fails when the two differ.

The site is built with MkDocs Material; its commands, the docs-test runner and its deploy are in
[docs/contributing/docs-site.md](docs/contributing/docs-site.md).

## CI

CI runs the checks of every area your change touches. How it is laid out is in
[docs/contributing/ci.md](docs/contributing/ci.md).

```mermaid
flowchart LR
  event["Push or pull request"] --> changes["Changes job<br/>(path filters)"]
  changes --> rust["Rust"]
  changes --> python["Python"]
  changes --> duckdb["DuckDB"]
  changes --> docs["Docs"]
  changes --> viewer["Viewer"]
  changes --> workflows["Workflows"]
  rust & python & duckdb & docs & viewer & workflows --> result["CI result"]
  classDef area fill:#dbeafe,stroke:#1d4ed8,color:#111
  classDef gate fill:#dcfce7,stroke:#15803d,color:#111
  class changes,rust,python,duckdb,docs,viewer,workflows area
  class result gate
```

## Profiling

To find where time goes before changing anything, sample it. Unix only; nothing to install beyond
`cargo` and `uv` (`make venv` brings `py-spy`).

```bash
make profile BENCH=process               # a core bench: tokenize, engine, check, process, write or compile
make profile BENCH=engine SECONDS=20     # longer sampling (default 10 seconds per benchmark)
make profile-py SCRIPT=crates/oxedi_py/scripts/profile_parse.py ARGS='FILE 300'
```

- `make profile` runs `cargo bench -p oxedi_core --bench BENCH -- --profile-time SECONDS`. For each
  benchmark it writes `flamegraph.svg` (open it in a browser) and `top.txt` (the 25 functions
  with the most samples of their own, with their share) into
  `target/criterion/<group>/<benchmark>/profile/`, and lists the files this run wrote.

  Without `--profile-time`, the benches run as always and nothing is sampled.
- `make profile-py` builds the extension in release mode into `.venv`, then runs the script
  twice under `py-spy`: `target/profile-py/flamegraph.svg` and `target/profile-py/stacks.txt`
  (one collapsed stack and its sample count per line).

  It sees Python frames; the time inside the Rust extension shows as the call into it, so profile
  the Rust side with `make profile`. The target fails when the script exits non-zero.
- The sampler is `pprof`, a development dependency of `oxedi_core` that only the benches use
  (`crates/oxedi_core/benches/common/profiler.rs`); `py-spy` is in the `profile` dependency group
  of `crates/oxedi_py/pyproject.toml`.

  Neither reaches a published artifact: `make deps-check` proves it.

## Sandbox

`make sandbox` runs a command over this checkout in a throwaway Docker container with no network,
so a build script, a test or a dependency cannot read your home directory, reach the network or
change what you run afterwards. The checkout is mounted read-only (files git ignores included, so
keep secrets out of it); the command works on a copy, and what it changed comes back as a patch
you apply with `git apply`. Its tools come from `flake.nix` through Nix, which runs only in a
container: nothing is installed on your machine.

```bash
make sandbox CMD="make gates"                      # any command; it runs with bash -c in the copy
make sandbox CMD="make viewer-test" TOOLS=viewer   # the viewer checks (TOOLS=wasm for Emscripten)
make sandbox-check                                 # prove the isolation from inside: every line says ok
make sandbox-pr PR=251                             # test a pull request from a clone [TARGET="..."]
make sandbox-clean                                 # remove this checkout's storage; ALL=1 removes all of it
```

```mermaid
sequenceDiagram
  actor you as You
  participant mk as make sandbox
  participant fetch as Fetch container
  participant run as Run container
  you->>mk: make sandbox CMD="..."
  mk->>mk: lock the checkout, prune old storage
  mk->>fetch: with the network, checkout read-only, no project code run
  fetch-->>mk: cargo fetch --locked, wheels only
  mk->>run: copy the checkout, your CMD with no network
  run-->>mk: exit status and the patch
  mk-->>you: git -C <checkout> apply <patch>
```

**What stays on the host.** Targets that need `git`, the network or tools the shells do not hold:
`make complexity`, `make py-test-nopyx12`, `make release-check`, `make ui-try` and
`make ui-storybook-serve` (they serve a port), the publishing targets, and the DuckDB (except
`make duckdb-wasm` and its checks) and docs targets. How a run works, its variables and its storage
are in [tools/sandbox/README.md](tools/sandbox/README.md).

## Releases

`make release-check TAG=v<version>` checks the tag, a clean tree and the changelog entry before
a release. The Python package and the DuckDB extension are versioned and tagged separately
(`v*` and `duckdb-v*`); see `make help` for the publishing targets.

## Complexity

### Targets

Per function: cyclomatic complexity (CCN) of 6–7, nesting no deeper than 3, at most 8 branches.
Flat per-variant dispatch (a big `Display` or kind `match`) is the expected exception. No pinned
tool counts branches apart from CCN, so the 8-branch limit is checked in review.

### The ratchet

Today's code is the baseline: nothing may get worse, and a function over a target may only
shrink. Two checks hold that line:

- Clippy (`make clippy`) caps cognitive complexity, nesting, function length and argument count
  at today's largest values, set in `clippy.toml`. Lower a ceiling when a refactor brings the
  largest function down. A Rust toolchain bump may need them measured again.
- `make complexity` (needs uv) measures CCN and nesting of every Rust, Python and JS function
  outside tests, benches, examples and tooling, with a pinned lizard (Python nesting with the
  `ast` module). It compares the functions over a target (CCN above 7, nesting above 3) with
  `.github/complexity-baseline.txt`, and fails on any duplicate block (below). CI runs it in the
  Workflows area (see [CI](#ci)). The tool is in `tools/complexity/` (see
  [tools/README.md](tools/README.md)); its tests run with `.github/scripts/lint.sh`.

```mermaid
flowchart LR
  change["Your change"] --> run["make complexity"]
  run --> lizard["lizard measures CCN and nesting"]
  lizard --> compare["Compare with<br/>.github/complexity-baseline.txt"]
  lizard --> dup["Look for duplicate blocks"]
  compare --> lines["FAIL, STALE, TOUCHED or MOVED"]
  dup --> dupline["DUPLICATE"]
  lines --> fix["The fix each line names"]
  dupline --> fix
  classDef step fill:#dbeafe,stroke:#1d4ed8,color:#111
  classDef out fill:#fef9c3,stroke:#a16207,color:#111
  class change,run,lizard,compare,dup step
  class lines,dupline,fix out
```

### What it reports

Every line says how to resolve it:

| Line | Means | What to do |
|---|---|---|
| `FAIL` | A function is over a target and not in the baseline, or worse than its entry. | Simplify it. |
| `STALE` | An entry is better than recorded, or its function is within the targets or gone. | Run `make complexity-update` and commit the baseline with the refactor, so the baseline shrinks. |
| `TOUCHED` | This change modifies a function that is in the baseline and leaves it over a target. | See [Touch it, fix it](#touch-it-fix-it). |
| `MOVED` | A file was moved or renamed, and a function in it matches its old entry, no worse. | Run `make complexity-update` to record the new path. |
| `DUPLICATE` | The same code is written in two or more places. | Write it once and use it from each place. |

### Duplicate code

`make complexity` also looks for copied code in every tracked Rust, Python and JavaScript file,
tests, benches, examples and tooling included, with the same pinned lizard (its duplicate
extension at its default size of 70 tokens). There is no baseline: every block it finds fails
with a `DUPLICATE` line naming each copy's file and lines.

A Rust module's list of its files is not code written twice: a block whose every line is a `mod`
declaration, an attribute or blank is not reported, so a `tests/mod.rs` can list one topic per
file of its module.

Remove a real duplicate at its cause: a helper or fixture each place calls, a table of cases or
`pytest.mark.parametrize`, a shared base class. Rewording one copy until it no longer matches
does not count.

### Touch it, fix it

A change that modifies a function listed in the baseline must leave it within the targets (CCN 7
or less, nesting 3 or less). The check diffs your change against the base (`origin/master`
locally, the base of the push or pull request in CI; set `COMPLEXITY_BASE` to use another ref)
and reports a `TOUCHED` line for each such function that is still over a target.

A function is modified when a changed line, committed or not, falls inside it, so moving or
re-indenting a function inside its file counts, and so does editing one in a file you rename.
Moving a file without editing its functions modifies nothing.

To fix it, find the cause and remove it with the fitting pattern or data structure: a table
instead of a chain of `if`s, an enum with a method instead of repeated `match`es, a parser that
reads one step per function. Splitting the function into pieces that call each other only moves
the complexity, so it does not count.

Flat per-variant dispatch is the one exception: record it with
`make complexity-update ACCEPT='path::function'`, which marks its baseline line `flat`, and
explain it in the pull request's **Intent**. When the check cannot find the base (no
`origin/master`, a shallow clone), it prints one line saying it skipped the touched check and
does not fail.

### Reviewed exceptions

Adding a variant to a flat dispatch, such as one more arm in an error's `Display`, raises its CCN
by one and is acceptable. Record it with `make complexity-update ACCEPT='path::function'`
(several separated by spaces) and say why in the pull request's **Intent**.

`ACCEPT` also marks the entry `flat`, which exempts it from the touch rule from then on, so use
it only for flat per-variant dispatch (an error's `Display`, a kind `match`). Nothing else is
accepted this way: fix the cause instead.

On a pull request, CI lists every added or raised entry, and every entry newly marked `flat`, in
the job summary, and changes to the baseline or `clippy.toml` need the maintainer's review
(`.github/CODEOWNERS`).
