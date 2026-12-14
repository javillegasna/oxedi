"""What a failed fetch says. fetch.sh writes the name of each step to a file before running it, so
after a failure the file names the command that failed, and the host gives that command's causes."""

from pathlib import Path

DOCKER_REFUSED = 125
# One entry per step fetch.sh names; a test holds the two together.
HINTS = {
    "cargo": "cargo fetch --locked failed: Cargo.lock does not match the workspace's Cargo.toml files, or "
             "crates.io did not answer · update Cargo.lock with cargo and commit it, or retry once the network is back",
    "uv": "uv could not install a venv from wheels: a pinned package has no wheel for Python 3.13 on Linux "
          "(nothing is built from source), a hash in docs/requirements.txt does not match, or PyPI did not answer "
          "· pin a version that ships a wheel, regenerate the hashes, or retry once the network is back",
    "bun": "bun install --frozen-lockfile failed: ui/bun.lock does not match ui/package.json, or the npm registry "
           "did not answer · run bun install --lockfile-only in ui/ with the Bun of ui/.bun-version and commit "
           "ui/bun.lock, or retry once the network is back",
}
NOT_STARTED = {
    True: "Docker refused the container before the fetch began · read Docker's message above",
    False: "the fetch stopped before its first command, while loading the shell's environment "
           "· read its output above",
}


def fetch_hint(status: int, step_file: Path) -> str:
    """The causes of the fetch's failure with `status`, from the step `step_file` names."""
    if not step_file.is_file():
        return NOT_STARTED[status == DOCKER_REFUSED]
    step = step_file.read_text().strip()
    return HINTS.get(step, f"the fetch failed at its step {step!r}, which has no hint · read its output above")
