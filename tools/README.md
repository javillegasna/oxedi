# Tools

Repository tools used both locally and in CI. A script that belongs to one crate stays in that
crate, and a script only CI runs stays in `.github/scripts/`.

## deps

The check that no development dependency reaches what oxedi publishes. `deps.py crates` compares
the normal dependencies `cargo tree` reports for `oxedi_core`, `oxedi_py` and `oxedi_duckdb`
with the allowed list kept in the script; `deps.py wheel` requires every
`Requires-Dist` of a built wheel to carry an `extra ==` marker of a user extra. `make deps-check`
runs the crate check and, when `make dist` left a wheel in `target/wheels`, the wheel check;
`make gates` includes it. `tests/deps.sh` proves both fail on a leak, with a fake `cargo` and
hand-built wheels.

## checks

The rule that says which checks a change needs. `areas.py` holds the areas as data: the paths each
one depends on, matched by git as glob pathspecs, and its commands, on the host or in the sandbox.
CI's `Changes` job and `make check-plan` / `make check` read it. `tests/checks.sh` runs its tests.

## complexity

The complexity ratchet. `complexity.sh` measures the cyclomatic complexity and nesting of every
Rust, Python and TypeScript (`ui/src`) function with the lizard `lizard.sh` pins and compares them with
`.github/complexity-baseline.txt` through `complexity.py`; `make complexity` and
`make complexity-update` run it. `complexity-baseline-diff.sh` reports, on a pull request, the
baseline entries the change adds or raises. `complexity.sh` also passes every tracked source file
to the duplicate check. A block that only lists modules (`mod` lines) is not a duplicate.
`tests/complexity.sh` checks the comparison and the duplicate report on
hand-written measurements and blocks, and measures a TypeScript file with the pinned lizard. CONTRIBUTING.md (Complexity) explains the targets and the
baseline.

## packages

The tools that build oxedi packages from implementation-guide sources. `packages/maps` reads a
pyx12 v1 map into a typed model (`read_map`); it parses the XML file with the standard library
and imports nothing from pyx12, and a map it cannot hold in the model is a `MapError` naming the
file, the node path, the problem and the fix. `tests/packages.sh` runs its tests on small
invented maps; `.github/scripts/lint.sh` runs it with the other tool tests.

`python3 -B -m tools.packages --maps DIR --map FILE ... --out DIR` (run from the repository root) is the command: it writes the
dictionary of the maps' release and each map's transaction set and guide under `--out`, at the path of their ids, prints one
line per finding and their count (findings do not fail it; an error exits 2). A guide's `version` is
GS08 when its map gives GS08 the guide's own id and no other code. What no map holds (a
guide's `balancing`, a dictionary element's `scale`) comes from a `--supplement`
file: a JSON list of entries `{"package": id, "reason": text, "patch": {...}}`, each an RFC 7386
patch of that package's `spec` that must say why, merged in file order; a member a removal leaves empty goes with it. Every package, supplemented
or not, is written in the layout of the built-in packages. An empty list, an entry without a
reason or patch, a package the run does not generate, and a patch leaf that changes nothing (a
value the package already holds, a `null` for a key it lacks, an empty object), a leaf that changes
the kind of what it replaces, a `null` inside a list, a number that is not finite, and a new
segment, element, loop or occurrence without the keys it needs (a stub left by a patch over a member
the maps renamed or moved) are refused, so a supplement that stops
applying is noticed. `make packages MAPS='835.5010.X221.A1.xml' OUT=dir` runs it over the maps folder
of the pyx12 installed in `.venv`, which it finds without importing pyx12. With `--envelope FILE`
(`ENVELOPE=file` for make), a full envelope package, each guide leaves out what that package
already states of the envelope segments' elements, and writes only what goes beyond it. With `--blocks FILE`
(`BLOCKS=file` for make), a blocks package of the maps' release, each transaction set is based on it and
marks each occurrence whose segment is a form of one of its blocks. With `--dictionary-author NAME`
(`DICTIONARY_AUTHOR=name`), the dictionary's id has that author, for a release whose `oxedi` one is taken. The built-in
5010 dictionary, transaction sets and guides are this command's output: `make builtin-packages`
regenerates them from the pyx12 maps `MAPS_5010` and `MAPS_4010` of `make/quality.mk` list, a release's together so its one
dictionary holds the segments of all, with the supplements in `packages/supplements/`. To add a guide, add its map there and run it: the
files it writes are the built-in. Maps of one transaction set share its package while they give the same one: the first map of a set in
the list writes it at the set's id, and a later map whose set differs writes its own copy at that id followed by its guide
(`oxedi/transaction-set/005010/837/X223A2`); sets are never merged. A supplement is needed only where the core refuses the map or a value is missing, and a Python test fails
when the committed files differ from what it writes.
The reader also takes pyx12's 4010 maps, which write three-digit positions (scaled into the
four-digit space) and composites without an xid (named by their reference, which a `<refdes>` may restate).
Where several places of one segment sit at one position of a loop and share a code, the code is the qualifier of the first
place in map order that lists it, as pyx12 reads a segment at the first place it fits; the run reports it. The built-in 4010 835 is not
generated: its packages are hand-written deltas over the 5010 ones, and
`crates/oxedi_py/tests/test_generated_packages.py` compares what they compose to with what the tool
writes from the 4010 835 map, each difference kept on purpose listed with its reason.

## sandbox

The runner of `make sandbox`, `make sandbox-pr`, `make sandbox-check` and `make sandbox-clean`: a
few standard-library Python modules, the scripts that run inside its containers (`fetch.sh`,
`inside.sh`, `check.sh`) and their tests (`tests/run.sh`, with a fake `docker`). Its tools come
from the root `flake.nix`. CONTRIBUTING.md (Sandbox) says when to use it, and sandbox/README.md
explains how a run works.
