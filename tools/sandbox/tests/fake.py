"""A fake `docker` on PATH for the tests: it logs each call as a JSON line and answers `info`,
`run` and `kill`; `info` names the daemon FAKE_DOCKER_ID, by default daemon-a. A run of inside.sh exits FAKE_DOCKER_STATUS after FAKE_DOCKER_SLEEP seconds and
writes FAKE_DOCKER_PATCH, when set, as the patch in the folder mounted at /out. With FAKE_FETCH_STEP
set, a run of fetch.sh names that step as the one it was running and exits FAKE_FETCH_STATUS."""

import json
import os
import tempfile
import unittest
from pathlib import Path

SCRIPT = """#!/usr/bin/env python3
import json, os, sys, time
with open(os.environ["FAKE_DOCKER_LOG"], "a") as log:
    log.write(json.dumps(sys.argv[1:]) + "\\n")
if sys.argv[1] == "info":
    print(json.dumps({"NCPU": 4, "MemTotal": 10_000_000_000, "ID": os.environ.get("FAKE_DOCKER_ID", "daemon-a")}))
if sys.argv[1] == "run" and sys.argv[-1] == "/sandbox/inside.sh":
    time.sleep(float(os.environ.get("FAKE_DOCKER_SLEEP", "0")))
    for arg in sys.argv:
        if arg.endswith(",dst=/out") and "FAKE_DOCKER_PATCH" in os.environ:
            out = arg.split("src=", 1)[1].split(",dst=")[0]
            open(os.path.join(out, "change.patch"), "w").write(os.environ["FAKE_DOCKER_PATCH"])
    sys.exit(int(os.environ.get("FAKE_DOCKER_STATUS", "0")))
if sys.argv[1] == "run" and "/sandbox/fetch.sh" in sys.argv and "FAKE_FETCH_STEP" in os.environ:
    for arg in sys.argv:
        if arg.endswith(",dst=/sandbox/fetch"):
            step = arg.split("src=", 1)[1].split(",dst=")[0]
            open(os.path.join(step, "step"), "w").write(os.environ["FAKE_FETCH_STEP"])
    sys.exit(int(os.environ["FAKE_FETCH_STATUS"]))
"""


class FakeDockerTest(unittest.TestCase):
    """Puts the fake first on PATH for each test; `calls()` reads what it was asked."""

    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.temp = Path(temp.name)
        fake = self.temp / "bin" / "docker"
        fake.parent.mkdir()
        fake.write_text(SCRIPT)
        fake.chmod(0o755)
        saved = dict(os.environ)
        self.addCleanup(lambda: (os.environ.clear(), os.environ.update(saved)))
        os.environ.update(PATH=f"{fake.parent}:{os.environ['PATH']}", FAKE_DOCKER_LOG=str(self.temp / "log"))

    def calls(self) -> list[list[str]]:
        log = self.temp / "log"
        return [json.loads(line) for line in log.read_text().splitlines()] if log.exists() else []
