import os
from pathlib import Path
from unittest import mock

import docker
from docker import Container, Mount
from errors import SandboxError
from settings import Daemon, DaemonId, Limits
from tests.fake import FakeDockerTest

LIMITS = Limits(cpus=2, memory_gb=3, timeout_s=5, prune_days=7)


def container(network: bool) -> Container:
    return Container(name="oxedi-sandbox-x", command=("bash", "/sandbox/inside.sh"),
                     mounts=(Mount(Path("/c"), "/src", False), Mount(Path("/t"), "/work/target", True)),
                     env=(("HOME", "/tmp/home"),), network=network, limits=LIMITS)


class DockerTest(FakeDockerTest):
    def test_the_daemon_size_and_identity_come_from_docker_info_and_docker_host(self):
        os.environ["DOCKER_HOST"] = "unix:///run/user/1000/docker.sock"
        identity = DaemonId(id="daemon-a", host="unix:///run/user/1000/docker.sock")
        self.assertEqual(docker.daemon(), Daemon(cpus=4, memory_bytes=10_000_000_000, identity=identity))

    def test_the_run_is_hardened_and_has_no_network(self):
        self.assertEqual(docker.run(container(network=False)), 0)
        call = self.calls()[0]
        for flags in (["--network", "none"], ["--cap-drop", "ALL"], ["--security-opt", "no-new-privileges"],
                      ["--user", f"{os.getuid()}:{os.getgid()}"], ["--memory", "3g"], ["--cpus", "2"]):
            self.assertIn(" ".join(flags), " ".join(call))
        self.assertIn("--read-only", call)
        self.assertIn("type=bind,src=/c,dst=/src,readonly", call)
        self.assertIn("type=bind,src=/t,dst=/work/target", call)
        self.assertIn(f"type=volume,src={docker.NIX_VOLUME},dst=/nix,readonly", call)
        self.assertEqual(call[-3:], [docker.RUN_IMAGE, "bash", "/sandbox/inside.sh"])

    def test_root_is_refused_before_docker_runs(self):
        with mock.patch("os.getuid", return_value=0), self.assertRaisesRegex(SandboxError, r"uid 0\) .* without sudo"):
            docker.run(container(network=False))
        self.assertEqual(self.calls(), [])

    def test_a_path_docker_would_split_is_refused(self):
        for path in ("/a,b", "/a b"):
            with self.subTest(path=path), self.assertRaisesRegex(SandboxError, "comma, a quote, a space"):
                Mount(Path(path), "/src", False).args()

    def test_the_fetch_keeps_the_network(self):
        docker.run(container(network=True))
        self.assertNotIn("none", self.calls()[0])

    def test_the_command_status_comes_back(self):
        os.environ["FAKE_DOCKER_STATUS"] = "3"
        self.assertEqual(docker.run(container(network=False)), 3)

    def test_a_run_past_the_timeout_is_killed_and_exits_124(self):
        os.environ["FAKE_DOCKER_SLEEP"] = "3"
        slow = Container(**{**container(False).__dict__, "limits": Limits(1, 1, 1, 7)})
        self.assertEqual(docker.run(slow), docker.TIMEOUT_STATUS)
        self.assertEqual(self.calls()[-1], ["kill", "oxedi-sandbox-x"])
