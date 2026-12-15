"""Which checks a change needs: the areas of the repository, the paths each one depends on and
the commands that check it. CI's Changes job and `make check` / `make check-plan` read this one
table. git matches the paths (glob pathspecs), so a pattern has one reading everywhere.

`changed` lists the changed areas, `plan` prints each area's commands or why it is not needed, and
`run` runs the commands of the changed areas in order, stopping at the first failure. The change is
the working tree, untracked files included, against the merge base of --base and HEAD.
"""

import argparse
import os
import shlex
import subprocess
import sys
from enum import Enum
from pathlib import Path
from typing import NamedTuple

DEFAULT_BASE = "origin/master"


class Where(Enum):
    """Where a command runs: on the host, or in `make sandbox` with the TOOLS shell it names."""

    HOST = "host"
    SANDBOX = "default"
    SANDBOX_VIEWER = "viewer"
    SANDBOX_WASM = "wasm"


class Command(NamedTuple):
    line: str
    where: Where

    def argv(self) -> list[str]:
        if self.where is Where.HOST:
            return shlex.split(self.line)
        return ["make", "sandbox", f"CMD={self.line}", f"TOOLS={self.where.value}"]

    def describe(self) -> str:
        if self.where is Where.HOST:
            return f"{self.line}   (on the host)"
        return f'make sandbox CMD="{self.line}" TOOLS={self.where.value}'


class Area(NamedTuple):
    name: str
    patterns: tuple[str, ...]
    commands: tuple[Command, ...]
    # What CI checks in this area that no local command repeats.
    ci_only: tuple[str, ...]


BUILD = ("Cargo.toml", "Cargo.lock", "Makefile", "make/**", "rust-toolchain.toml", ".cargo/**")

AREAS: tuple[Area, ...] = (
    Area(
        "rust",
        ("crates/**", *BUILD, "clippy.toml",
         # make readme-py-check compares it with crates/oxedi_py/README.md.
         "README.md",
         # make deps-check runs in the Rust job.
         "tools/deps/**", ".github/**"),
        (Command("make gates", Where.SANDBOX),),
        (),
    ),
    Area(
        "python",
        ("crates/oxedi_core/**", "crates/oxedi_py/**", "crates/oxedi_py/scripts/**",
         # smoke_wheel.sh runs the wheel check.
         "tools/deps/**",
         # The generator's packages are proven by a Python test of the core.
         "tools/packages/**", *BUILD, "LICENSE", "THIRD_PARTY_NOTICES", ".github/actions/**",
         ".github/workflows/ci.yml", ".github/workflows/_python.yml"),
        (Command("make py-test", Where.SANDBOX),),
        ("the wheel smoke test and the oldest supported dependencies",),
    ),
    Area(
        "duckdb",
        ("crates/oxedi_core/**", "crates/oxedi_duckdb/**", "crates/oxedi_py/**", *BUILD,
         ".gitmodules",
         # The browser test of the WASM build and what it installs.
         "ui/tests/duckdb-wasm/**", "ui/tests/browser.mjs", "ui/package.json", "ui/bun.lock", "ui/.bun-version",
         ".github/actions/**",
         ".github/workflows/ci.yml", ".github/workflows/_duckdb.yml"),
        (Command("make release", Where.HOST), Command("make test_release", Where.HOST),
         Command("make duckdb-oracle", Where.HOST),
         Command("make duckdb-wasm && make duckdb-wasm-size-check", Where.SANDBOX_WASM),
         Command("make duckdb-wasm-test", Where.SANDBOX_VIEWER)),
        ("the stable and latest DuckDB versions (locally, the one `make configure_ci` recorded)",),
    ),
    Area(
        "docs",
        ("docs/**", "mkdocs.yml", "README.md", "crates/oxedi_core/**", "crates/oxedi_duckdb/**",
         "crates/oxedi_py/**", *BUILD, ".gitmodules", ".github/actions/**",
         # The deploy publishes the UI package's bundle and its engine beside the site.
         "ui/**",
         ".github/workflows/docs.yml", ".github/workflows/ci.yml", ".github/workflows/_docs.yml",
         # The deploy dry run runs these.
         ".github/scripts/deploy-docs.sh", ".github/scripts/is-latest-minor.sh",
         ".github/scripts/publish-viewer.sh", ".github/scripts/pages-folders.sh"),
        (Command("make release", Where.HOST), Command("make docs", Where.HOST),
         Command("make docs-test", Where.HOST),
         Command("make duckdb-wasm", Where.SANDBOX_WASM),
         Command("make docs ui-site-build docs-viewer-test", Where.SANDBOX_VIEWER)),
        ("the deploy dry run, which needs the gh-pages branch",),
    ),
    Area(
        "viewer",
        ("crates/oxedi_core/**", "crates/oxedi_py/**", "crates/oxedi_wasm/**", "viewer/**",
         "docs/llms.txt", "docs/requirements.txt",
         # The UI package, its Bun version file included, is built and tested in this area's job.
         "ui/**", *BUILD, ".github/actions/**",
         ".github/workflows/ci.yml", ".github/workflows/_viewer.yml",
         ".github/scripts/publish-viewer.sh", ".github/scripts/pages-folders.sh"),
        # One make call, so the module the viewer and the UI package share is built once.
        (Command("make ui-tokens-check viewer-test wasm-size-check ui-build ui-bundle-check ui-test", Where.SANDBOX_VIEWER),),
        ("clippy for the wasm32 target and the publish dry run",),
    ),
    Area(
        "workflows",
        (".github/workflows/**", ".github/scripts/**", "tools/**", ".github/actions/setup-uv/**",
         ".github/complexity-baseline.txt",
         # lint.sh runs zizmor over it.
         ".github/dependabot.yml",
         # The complexity ratchet measures these; its duplicate check reads every source file.
         "**/*.rs", "**/*.py", "**/*.js", "**/*.mjs", "**/*.cjs"),
        (Command(".github/scripts/lint.sh", Where.HOST), Command("make complexity", Where.HOST)),
        (),
    ),
)


class AreasError(Exception):
    """A failure that stops the script; the text says what failed and what to do."""


def pathspec(pattern: str) -> str:
    return f":(glob){pattern}"


def run_git(root: Path, *args: str) -> subprocess.CompletedProcess[str]:
    try:
        return subprocess.run(["git", *args], cwd=root, capture_output=True, text=True, check=False)
    except FileNotFoundError:
        raise AreasError("git is not on the PATH: install git, then run this again") from None


def git(root: Path, *args: str) -> str:
    done = run_git(root, *args)
    if done.returncode != 0:
        raise AreasError(f"git {' '.join(args)} failed in {root}: {done.stderr.strip()}")
    return done.stdout


def missing_base(root: Path, ref: str) -> str:
    if git(root, "rev-parse", "--is-shallow-repository").strip() == "true":
        return (f"base {ref!r} is not in this shallow clone: fetch it with its history "
                f"(git fetch --unshallow origin), or pass a --base the clone holds")
    return (f"base {ref!r} does not exist in this repository: run `git fetch origin`, "
            f"or pass an existing commit with --base")


def merge_base(root: Path, ref: str) -> str:
    if run_git(root, "rev-parse", "--verify", "--quiet", f"{ref}^{{commit}}").returncode != 0:
        raise AreasError(missing_base(root, ref))
    found = run_git(root, "merge-base", ref, "HEAD")
    if found.returncode != 0:
        raise AreasError(f"base {ref!r} and HEAD share no history in this clone: if it is "
                         f"shallow, run `git fetch --unshallow origin`")
    return found.stdout.strip()


def touches(root: Path, base: str, area: Area) -> bool:
    specs = [pathspec(pattern) for pattern in area.patterns]
    diff = git(root, "diff", "--name-only", "--no-renames", base, "--", *specs)
    return bool(diff.strip() or git(root, "ls-files", "--others", "--exclude-standard", "--", *specs).strip())


def changed_areas(root: Path, ref: str) -> list[Area]:
    base = merge_base(root, ref)
    return [area for area in AREAS if touches(root, base, area)]


def write_github_output(changed: list[Area]) -> None:
    target = os.environ.get("GITHUB_OUTPUT", "")
    if not target:
        raise AreasError("--github-output needs GITHUB_OUTPUT set to the step's output file: "
                         "GitHub Actions sets it; leave the option out when running locally")
    with open(target, "a", encoding="utf-8") as out:
        out.writelines(f"{area.name}={str(area in changed).lower()}\n" for area in AREAS)


def cmd_changed(root: Path, args: argparse.Namespace) -> int:
    changed = list(AREAS) if args.all else changed_areas(root, args.base)
    if args.github_output:
        write_github_output(changed)
    print("\n".join(area.name for area in changed))
    return 0


def plan_lines(area: Area, needed: bool) -> list[str]:
    if not needed:
        return [f"{area.name}: not needed: no file of this area changed"]
    lines = [f"{area.name}:"] + [f"  {command.describe()}" for command in area.commands]
    return lines + [f"  CI also runs {check}" for check in area.ci_only]


def cmd_plan(root: Path, args: argparse.Namespace) -> int:
    changed = changed_areas(root, args.base)
    for area in AREAS:
        print("\n".join(plan_lines(area, area in changed)))
    return 0


def run_area(root: Path, area: Area) -> int:
    for command in area.commands:
        print(f"==> {area.name}: {command.describe()}", flush=True)
        code = subprocess.run(command.argv(), cwd=root, check=False).returncode
        if code != 0:
            print(f"check failed: area {area.name}, command `{command.describe()}` exited {code}; "
                  f"fix it and run make check again", file=sys.stderr)
            return code
    return 0


def cmd_run(root: Path, args: argparse.Namespace) -> int:
    changed = changed_areas(root, args.base)
    code = next((code for code in (run_area(root, area) for area in changed) if code != 0), 0)
    skipped = [area.name for area in AREAS if area not in changed]
    print(f"not needed (no file of these areas changed): {', '.join(skipped) or 'none'}")
    return code


def parse(argv: list[str]) -> argparse.Namespace:
    parser = argparse.ArgumentParser(prog="areas.py", description=__doc__.split("\n\n")[0])
    commands = parser.add_subparsers(dest="command", required=True)
    for name, handler in (("changed", cmd_changed), ("plan", cmd_plan), ("run", cmd_run)):
        sub = commands.add_parser(name)
        sub.add_argument("--base", default=DEFAULT_BASE, help="compare with the merge base of this ref and HEAD")
        sub.set_defaults(handler=handler)
        if name == "changed":
            sub.add_argument("--github-output", action="store_true", help="also write <area>=true|false to $GITHUB_OUTPUT")
            sub.add_argument("--all", action="store_true", help="every area, whatever changed")
    return parser.parse_args(argv)


def main(argv: list[str]) -> int:
    args = parse(argv)
    try:
        root = Path(git(Path.cwd(), "rev-parse", "--show-toplevel").strip())
        return args.handler(root, args)
    except AreasError as error:
        print(f"areas: {error}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
