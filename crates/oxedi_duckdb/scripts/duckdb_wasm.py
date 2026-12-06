#!/usr/bin/env python3
"""Checks around the DuckDB-WASM build of the extension.

pin:        prints the Emscripten version DuckDB's extension-ci-tools build with: the `version:`
            of the one `emscripten-core/setup-emsdk` step of their distribution workflow.
emscripten: fails unless `emcc --version` is that version.
size FILE:  fails when FILE, gzipped, is more than ALLOWED_GROWTH_PERCENT above the recorded size.
record FILE: writes FILE's gzipped size as the recorded size.

usage: duckdb_wasm.py {pin,emscripten} | duckdb_wasm.py {size,record} FILE
Exit status 0 when the check passes, 1 when it fails or cannot run.
"""

import gzip
import re
import subprocess
import sys
from pathlib import Path

CRATE = Path(__file__).resolve().parents[1]
WORKFLOW = CRATE / "extension-ci-tools/.github/workflows/_extension_distribution.yml"
RECORDED = CRATE / "wasm-size.txt"
# The growth of the gzipped extension over the recorded size that fails the size check.
ALLOWED_GROWTH_PERCENT = 25
SETUP_EMSDK = re.compile(r"uses:\s*emscripten-core/setup-emsdk@")
VERSION_KEY = re.compile(r"version:\s*['\"]?([^'\"\s#]*)")
EXACT = re.compile(r"\d+\.\d+\.\d+")
EMCC_VERSION = re.compile(r"\)\s+(\d+\.\d+\.\d+)")
RECORD_FIX = "run `make duckdb-wasm-size-record` after `make duckdb-wasm` and commit the file"


class CheckError(Exception):
    """A check that failed or cannot run: what failed, where, and what to do."""

    def __init__(self, what: str, where: str, fix: str):
        super().__init__(f"duckdb-wasm: {what} · {where} · {fix}")


def step_versions(lines: list[str], start: int) -> list[str]:
    """The `version:` values of the step whose `uses:` is lines[start]: the lines indented at least
    as far as that `uses:` key, up to the next step."""
    indent = lines[start].index("uses:")
    versions = []
    for line in lines[start + 1:]:
        if line.strip() and len(line) - len(line.lstrip()) < indent:
            break
        found = VERSION_KEY.match(line.strip())
        if found:
            versions.append(found.group(1))
    return versions


def workflow_lines(workflow: Path) -> list[str]:
    if not workflow.is_file():
        raise CheckError("DuckDB's extension-ci-tools are not checked out", str(workflow),
                         "run `git submodule update --init`")
    return workflow.read_text().splitlines()


def the_one_pin(lines: list[str], where: str) -> str:
    """The version of the one setup-emsdk step, refused when there is no step, several, or a step
    without exactly one version."""
    steps = [step_versions(lines, number) for number, line in enumerate(lines) if SETUP_EMSDK.search(line)]
    pins = [version for versions in steps for version in versions]
    if len(steps) != 1 or len(pins) != 1:
        raise CheckError(f"expected one emscripten-core/setup-emsdk step with one version, found {len(steps)} "
                         f"step(s) and the versions {pins}", where,
                         "read the workflow and teach crates/oxedi_duckdb/scripts/duckdb_wasm.py where the pin now is")
    return pins[0]


def pinned_version(workflow: Path) -> str:
    pin = the_one_pin(workflow_lines(workflow), str(workflow))
    if not EXACT.fullmatch(pin):
        raise CheckError(f"the Emscripten pin {pin!r} is not an exact X.Y.Z version", str(workflow),
                         "use extension-ci-tools at a commit that pins an exact version")
    return pin


def emcc_version(output: str) -> str:
    found = EMCC_VERSION.search(output.partition("\n")[0])
    if found is None:
        raise CheckError(f"no X.Y.Z version in the first line of `emcc --version`: {output[:120]!r}", "emcc",
                         "check that emcc is Emscripten's compiler")
    return found.group(1)


def check_emscripten(pinned: str, built: str) -> str:
    if built != pinned:
        raise CheckError(f"emcc is Emscripten {built}, DuckDB's build tools use {pinned}", str(WORKFLOW),
                         f"install Emscripten {pinned} (emsdk install {pinned}), or move the sandbox's "
                         "nixpkgs to a revision with it")
    return f"duckdb-wasm: emcc is Emscripten {built}, as DuckDB's build tools pin"


def run_emcc() -> str:
    try:
        return subprocess.run(["emcc", "--version"], capture_output=True, text=True, check=True).stdout
    except (OSError, subprocess.CalledProcessError) as error:
        raise CheckError(f"`emcc --version` failed: {error}", "PATH",
                         "run it in `make sandbox TOOLS=wasm`, or install and activate emsdk") from error


def gzipped_size(artifact: Path) -> int:
    if not artifact.is_file():
        raise CheckError("the built extension is missing", str(artifact), "run `make duckdb-wasm` first")
    return len(gzip.compress(artifact.read_bytes(), compresslevel=9, mtime=0))


def recorded_size(record: Path) -> int:
    text = record.read_text().strip() if record.is_file() else "missing"
    if not text.isdecimal() or int(text) == 0:
        raise CheckError(f"the recorded size {text!r} is not a positive number of bytes", str(record), RECORD_FIX)
    return int(text)


def check_size(recorded: int, built: int) -> str:
    growth = f"{built:,} bytes gzipped against {recorded:,} recorded"
    if built * 100 > recorded * (100 + ALLOWED_GROWTH_PERCENT):
        raise CheckError(f"the extension grew more than {ALLOWED_GROWTH_PERCENT} %: {growth}", str(RECORDED),
                         f"find what grew it; if the growth is wanted, {RECORD_FIX}")
    return f"duckdb-wasm: {growth}, within {ALLOWED_GROWTH_PERCENT} %"


def record_size(artifact: Path) -> str:
    size = gzipped_size(artifact)
    RECORDED.write_text(f"{size}\n")
    return f"duckdb-wasm: recorded {size:,} bytes gzipped in {RECORDED}"


COMMANDS = {
    "pin": lambda: pinned_version(WORKFLOW),
    "emscripten": lambda: check_emscripten(pinned_version(WORKFLOW), emcc_version(run_emcc())),
    "size": lambda artifact: check_size(recorded_size(RECORDED), gzipped_size(Path(artifact))),
    "record": lambda artifact: record_size(Path(artifact)),
}


def main(args: list[str]) -> int:
    if not args or args[0] not in COMMANDS or COMMANDS[args[0]].__code__.co_argcount != len(args) - 1:
        print(__doc__, file=sys.stderr)
        return 1
    try:
        print(COMMANDS[args[0]](*args[1:]))
    except CheckError as error:
        print(error, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
