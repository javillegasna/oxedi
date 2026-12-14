import tempfile
import unittest
from pathlib import Path

from errors import SandboxError
from settings import DaemonId
from shellenv import check_builder, recorded

ROOTFUL = DaemonId(id="daemon-a", host="unix:///var/run/docker.sock")
ROOTLESS = DaemonId(id="daemon-b", host="unix:///run/user/1000/docker.sock")


class ShellEnvTest(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.path = Path(temp.name) / "viewer-k.sh"

    def test_the_daemon_that_built_the_environment_may_source_it_by_any_docker_host(self):
        self.path.write_text(recorded(ROOTFUL) + "export PATH=/nix/store/x\n")
        check_builder(self.path, "viewer", ROOTFUL)
        check_builder(self.path, "viewer", DaemonId(id="daemon-a", host=""))

    def test_another_daemon_is_refused_naming_both_and_the_two_ways_out(self):
        self.path.write_text(recorded(ROOTFUL))
        with self.assertRaises(SandboxError) as caught:
            check_builder(self.path, "viewer", ROOTLESS)
        self.assertEqual(str(caught.exception), (
            "sandbox: the viewer shell's environment was built under the Docker daemon daemon-a "
            "(DOCKER_HOST=unix:///var/run/docker.sock), whose Nix volume holds its tools, not under this one, "
            f"daemon-b (DOCKER_HOST=unix:///run/user/1000/docker.sock) · {self.path} · run under the daemon that "
            f"built it, with DOCKER_HOST=unix:///var/run/docker.sock, or delete {self.path} so that this daemon "
            "builds its own"))

    def test_an_environment_that_records_no_daemon_is_refused_with_what_to_delete(self):
        self.path.write_text("export PATH=/nix/store/x\n")
        with self.assertRaises(SandboxError) as caught:
            check_builder(self.path, "viewer", ROOTLESS)
        self.assertEqual(str(caught.exception), (
            "sandbox: the viewer shell's environment records no Docker daemon, so its tools may be in another "
            "daemon's Nix volume, not in that of daemon-b (DOCKER_HOST=unix:///run/user/1000/docker.sock) · "
            f"{self.path} · delete {self.path}, and this daemon builds the environment again and records itself"))

    def test_the_record_is_a_comment_line_the_shell_skips(self):
        self.assertEqual(recorded(ROOTFUL), "# built under the Docker daemon daemon-a\tunix:///var/run/docker.sock\n")
