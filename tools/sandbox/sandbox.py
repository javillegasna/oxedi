"""Runs a command over a checkout in the sandbox; make/sandbox.mk calls it, isolated (python3 -I).

    sandbox.py run   --root DIR --tools SHELL           the command in SANDBOX_CMD over DIR
    sandbox.py pr    --root DIR --tools SHELL --pr N    the command in SANDBOX_TARGET over pull request N
    sandbox.py clean --root DIR [--all]                 DIR's storage, or the whole store and /nix
    sandbox.py kept  --root DIR                         prints where DIR's runs keep their build folder

The tools always come from DIR's flake and this folder's scripts, also for a pull request, whose
clone is only the checkout. Exit status: the command's, 124 past SANDBOX_TIMEOUT, 130 on Ctrl-C,
2 when the sandbox refuses.
"""

import argparse
import os
import sys
import time
from datetime import datetime
from pathlib import Path

# Isolated mode leaves the script's own folder out of sys.path.
sys.path.insert(0, str(Path(__file__).resolve().parent))

import docker  # noqa: E402
import plan  # noqa: E402
import settings  # noqa: E402
from checkout import FLAKE_FILES, clone_pull_request, flake_key, listed_files  # noqa: E402
from errors import SandboxError  # noqa: E402
from failure import fetch_hint  # noqa: E402
from lock import held  # noqa: E402
from prune import clean_all, clean_checkout, prune, remove  # noqa: E402
from shellenv import check_builder, recorded  # noqa: E402
from store import CheckoutStore, Store, store_root  # noqa: E402

# Installed by every fetch from nothing, so the fetch never runs what a run left there.
REINSTALLED = ("venv", "venv-docs", "node_modules")
STATUS_REASONS = {docker.TIMEOUT_STATUS: "the run went past SANDBOX_TIMEOUT and was killed",
                  docker.INTERRUPT_STATUS: "the run was stopped with Ctrl-C and killed"}


def say(line: str) -> None:
    print(f"sandbox: {line}", file=sys.stderr, flush=True)


def ensure_env(store: Store, tools: settings.Tools, flake_root: Path, daemon: settings.DaemonId) -> Path:
    """The dev shell's environment file, written by Nix when the flake's files are new; one that
    another daemon built is refused, since its tools are in that daemon's Nix volume."""
    path = store.env_file(tools, flake_key(flake_root))
    if path.is_file():
        check_builder(path, tools.value, daemon)
    else:
        say(f"building the {tools.value} shell's environment with Nix")
        text = recorded(daemon) + docker.nix_env(tools.value, flake_root, FLAKE_FILES)
        path.parent.mkdir(parents=True, exist_ok=True)
        partial = path.with_suffix(".partial")
        partial.write_text(text)
        partial.replace(path)
    os.utime(path)
    return path


def keep_patch(own: CheckoutStore) -> Path:
    """Moves the run's patch to a name of its own, so no later run replaces it."""
    kept = own.kept_patch(datetime.now().strftime("%Y%m%d-%H%M%S-%f"))
    own.patch.replace(kept)
    return kept


def report_patch(own: CheckoutStore, checkout: Path) -> None:
    """Three outcomes: no record (the run ended before writing one), no change, or a patch."""
    if not own.patch.is_file():
        say("the run ended before its changes were recorded; nothing came back")
    elif own.patch.stat().st_size == 0:
        own.patch.unlink()
        say("the run changed no tracked or new file")
    else:
        kept = keep_patch(own)
        say(f"the run changed files; the patch is {kept}\n  apply it with: git -C {checkout} apply {kept}")


def report_earlier(own: CheckoutStore) -> None:
    """Names the patches earlier runs left; they are never deleted by a run."""
    if own.patch.is_file():
        keep_patch(own)
    patches = own.patches()
    if patches:
        say(f"{len(patches)} earlier patch(es) kept in {own.out}, the latest {patches[-1].name}; "
            "this run copies the checkout without them, so apply or delete them")


def phases(request: plan.Request, store: Store, env_file: Path, limits: settings.Limits) -> int:
    own = store.checkout(request.checkout)
    for name in REINSTALLED:
        for entry in own.kept(name).glob("*") if own.kept(name).is_dir() else ():
            remove(entry)
    report_earlier(own)
    own.fetch_step.unlink(missing_ok=True)
    status = docker.run(plan.fetch(request, store, env_file, limits))
    if status != 0:
        say(f"the fetch exited {status}: {fetch_hint(status, own.fetch_step)}")
        return status
    own.files.write_bytes(b"\0".join(os.fsencode(name) for name in listed_files(request.checkout)))
    status = docker.run(plan.run(request, store, env_file, limits))
    say(STATUS_REASONS.get(status, f"the command exited {status}"))
    report_patch(own, request.checkout)
    return status


def execute(request: plan.Request, flake_root: Path) -> int:
    daemon = docker.daemon()
    limits = settings.limits(os.environ, daemon)
    store = Store.at(store_root(os.environ))
    own = store.checkout(request.checkout)
    with held(own.lock, request.checkout):
        for path in prune(store, own, limits.prune_days, time.time()):
            say(f"pruned {path}")
        own.prepare(request.checkout, plan.KEPT_BY_TOOLS[request.tools])
        say(f"{request.tools.value} shell, {limits.cpus} CPUs, {limits.memory_gb} GB, {limits.timeout_s} s, "
            f"storage {own.root}")
        return phases(request, store, ensure_env(store, request.tools, flake_root, daemon.identity), limits)


def run_action(args: argparse.Namespace) -> int:
    command = settings.command(os.environ, "SANDBOX_CMD", "CMD")
    return execute(plan.Request(args.root, args.tools, command), args.root)


def pr_action(args: argparse.Namespace) -> int:
    command = settings.command(os.environ, "SANDBOX_TARGET", "TARGET")
    clone = Store.at(store_root(os.environ)).pr(args.pr)
    clone.parent.mkdir(parents=True, exist_ok=True)
    clone_pull_request(args.root, args.pr, clone)
    return execute(plan.Request(clone, args.tools, command), args.root)


def clean_action(args: argparse.Namespace) -> int:
    store = Store.at(store_root(os.environ))
    if args.all:
        clean_all(store)
        docker.remove_nix_volume()
    else:
        clean_checkout(store.checkout(args.root), args.root)
    return 0


def kept_action(args: argparse.Namespace) -> int:
    print(Store.at(store_root(os.environ)).checkout(args.root).kept("build"))
    return 0


ACTIONS = {"run": run_action, "pr": pr_action, "clean": clean_action, "kept": kept_action}


def parser() -> argparse.ArgumentParser:
    top = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    actions = top.add_subparsers(dest="name", required=True)
    subs = {name: actions.add_parser(name) for name in ACTIONS}
    for name, sub in subs.items():
        sub.set_defaults(action=ACTIONS[name])
        sub.add_argument("--root", type=lambda text: Path(text).resolve(), required=True)
        sub.add_argument("--tools", type=settings.Tools.named, default=settings.Tools.DEFAULT)
    subs["pr"].add_argument("--pr", type=lambda text: settings.number({"PR": text}, "PR", 1), required=True)
    subs["clean"].add_argument("--all", action="store_true")
    return top


def main(argv: list[str]) -> int:
    try:
        args = parser().parse_args(argv)
        return args.action(args)
    except SandboxError as error:
        print(error, file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
