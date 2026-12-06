"""Reads the Emscripten version DuckDB's build tools pin and derives from it the build argument and the
tag of the Emscripten image.

The version is the one DuckDB's build tools pin, in the `version:` of the
`emscripten-core/setup-emsdk` step of their distribution workflow, read from the submodule; no file
of ours writes it, so a bump of the submodule is a new build argument and a new tag. Every failure is
one `PinError` line that starts with `sandbox-image-emscripten:`.

    python3 -I emscripten_image.py version --root DIR
    python3 -I emscripten_image.py build-args --root DIR
    python3 -I emscripten_image.py tag --root DIR --base TAG
"""

import argparse
import hashlib
import re
import sys
from pathlib import Path

PREFIX = "sandbox-image-emscripten:"
SUBMODULE = "crates/oxedi_duckdb/extension-ci-tools"
WORKFLOW = f"{SUBMODULE}/.github/workflows/_extension_distribution.yml"
SETUP_EMSDK = "emscripten-core/setup-emsdk"
DOCKERFILE = "tools/sandbox/Dockerfile.emscripten"
# This file: it derives the version the build installs.
EMSCRIPTEN_IMAGE = "tools/sandbox/emscripten_image.py"
IMAGE_REPOSITORY = "oxedi-sandbox-emscripten"
# Read, in this order, by the tag after the base tag and the version; each one is an input of the build.
TAG_INPUTS = (DOCKERFILE, EMSCRIPTEN_IMAGE)
STEP_START = re.compile(r"^(\s*)- ")
VERSION_LINE = re.compile(r"^\s*version:\s*(.*?)\s*(?:#.*)?$")
EXACT = re.compile(r"\d+\.\d+\.\d+")


class PinError(SystemExit):
    """The version cannot be read: the message says what failed, where and what to do. A `SystemExit`,
    so the command line ends with that one line and status 1."""

    def __init__(self, message: str):
        super().__init__(f"{PREFIX} {message}")


def indent(line: str) -> int:
    return len(line) - len(line.lstrip())


def step_lines(lines: list[str], at: int, column: int) -> list[str]:
    """The lines of the workflow step whose key at `column` is on line `at`: from the list item (`- `)
    that opens it, the nearest one at or above `at` indented less than that key, to the next line
    indented no deeper than that item. A line in no list item stands alone, so a pin beside it is
    never taken for its step's."""
    start = next((i for i in range(at, -1, -1)
                  if (item := STEP_START.match(lines[i])) and len(item.group(1)) < column), at)
    depth = indent(lines[start])
    end = next((i for i in range(start + 1, len(lines)) if lines[i].strip() and indent(lines[i]) <= depth),
               len(lines))
    return lines[start:end]


def pinned_versions(text: str) -> list[str]:
    """Every `version:` value of every setup-emsdk step, unquoted, in the order of the workflow. A
    commented-out `uses:` opens no step, so it never lends its name to the step above it."""
    lines = text.splitlines()
    steps = [step_lines(lines, i, line.index("uses:"))
             for i, line in enumerate(lines)
             if f"uses: {SETUP_EMSDK}@" in line and not line.lstrip().startswith("#")]
    found = (VERSION_LINE.match(line) for lines_of_step in steps for line in lines_of_step)
    return [match.group(1).strip("'\"") for match in found if match]


def emscripten_version(checkout: Path) -> str:
    """The exact X.Y.Z the workflow pins; a missing workflow, no pin, two pins or a pin that is not
    exact is refused with the reason."""
    path = checkout / WORKFLOW
    if not path.is_file():
        raise PinError(f"{WORKFLOW} is missing under {checkout}, so the submodule {SUBMODULE} is not checked out; "
                       "run git submodule update --init")
    try:
        versions = list(dict.fromkeys(pinned_versions(path.read_text(encoding="utf-8"))))
    except (OSError, UnicodeDecodeError) as error:
        raise PinError(f"cannot read {WORKFLOW} under {checkout}: {error}") from error
    if not versions:
        raise PinError(f"{WORKFLOW} has no {SETUP_EMSDK} step with a version: line; read the workflow and make "
                       f"{EMSCRIPTEN_IMAGE} follow its new shape")
    if len(versions) > 1:
        raise PinError(f"{WORKFLOW} pins more than one Emscripten version in its {SETUP_EMSDK} steps "
                       f"({', '.join(versions)}); read the workflow and make {EMSCRIPTEN_IMAGE} take the one "
                       "DuckDB builds with")
    if not EXACT.fullmatch(versions[0]):
        raise PinError(f"{WORKFLOW} pins Emscripten '{versions[0]}', not an exact X.Y.Z; the image needs an "
                       "exact version to check its archives against")
    return versions[0]


def build_args(checkout: Path) -> list[str]:
    return ["--build-arg", f"EMSCRIPTEN_VERSION={emscripten_version(checkout)}"]


def tag(checkout: Path, base_tag: str) -> str:
    digest = hashlib.sha256(base_tag.encode("utf-8"))
    digest.update(f"\0{emscripten_version(checkout)}\0".encode("utf-8"))
    for relative in TAG_INPUTS:
        try:
            digest.update((checkout / relative).read_bytes())
        except OSError as error:
            raise PinError(f"cannot read {relative} under {checkout}: {error}") from error
    return f"{IMAGE_REPOSITORY}:{digest.hexdigest()[:12]}"


def image_tag(text: str) -> str:
    """A `--base` value: a base image tag, never empty."""
    if not text:
        raise argparse.ArgumentTypeError("the base image tag is empty")
    return text


def main(argv: list[str]) -> int:
    """Each command has its own arguments, so `tag` requires `--base` and the others take none."""
    parser = argparse.ArgumentParser(prog="emscripten_image.py")
    commands = parser.add_subparsers(dest="command", required=True)
    for name in ("version", "build-args", "tag"):
        command = commands.add_parser(name)
        command.add_argument("--root", type=Path, required=True)
    commands.choices["tag"].add_argument("--base", type=image_tag, required=True)
    options = parser.parse_args(argv)
    printers = {
        "version": lambda: emscripten_version(options.root),
        "build-args": lambda: "\n".join(build_args(options.root)),
        "tag": lambda: tag(options.root, options.base),
    }
    print(printers[options.command]())
    return 0

if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
