"""A fake `docker` on PATH for the tests: it logs each call as a JSON line and answers `info`,
`run` (exit status FAKE_DOCKER_STATUS after FAKE_DOCKER_SLEEP seconds) and `kill`."""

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
    print(json.dumps({"NCPU": 4, "MemTotal": 10_000_000_000}))
if sys.argv[1] == "run":
    time.sleep(float(os.environ.get("FAKE_DOCKER_SLEEP", "0")))
    sys.exit(int(os.environ.get("FAKE_DOCKER_STATUS", "0")))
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
