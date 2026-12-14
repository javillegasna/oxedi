import io
import os
from contextlib import redirect_stderr, redirect_stdout

import sandbox
from settings import DaemonId
from tests.fake import FakeDockerTest
from tests.test_checkout import repo


class SandboxTest(FakeDockerTest):
    def setUp(self):
        super().setUp()
        os.environ["XDG_CACHE_HOME"] = str(self.temp / "cache")
        self.checkout = repo(self.temp / "checkout")

    def run_main(self, *args: str) -> int:
        return sandbox.main(["run", "--root", str(self.checkout), *args])

    def ready_env(self, first_line: str = sandbox.recorded(DaemonId(id="daemon-a", host=""))):
        """The default shell's environment file, as the fake daemon would have built it."""
        envs = self.temp / "cache" / "oxedi-sandbox" / "shared" / "env"
        envs.mkdir(parents=True, exist_ok=True)
        path = envs / f"default-{sandbox.flake_key(self.checkout)}.sh"
        path.write_text(first_line)
        return path

    def reported(self) -> tuple[int, str]:
        """Runs `make gates`; the status and what the run said."""
        os.environ["SANDBOX_CMD"] = "make gates"
        said = io.StringIO()
        with redirect_stderr(said):
            status = self.run_main()
        return status, said.getvalue()

    def own(self):
        return sandbox.Store.at(sandbox.store_root(os.environ)).checkout(self.checkout.resolve())

    def test_a_run_that_wrote_no_record_says_nothing_came_back(self):
        self.ready_env()
        os.environ["FAKE_DOCKER_STATUS"] = "124"
        status, said = self.reported()
        self.assertEqual(status, 124)
        self.assertIn("ended before its changes were recorded; nothing came back", said)
        self.assertNotIn("changed no tracked or new file", said)

    def test_each_patch_is_kept_under_its_own_name_and_named_by_the_next_run(self):
        os.environ["FAKE_DOCKER_PATCH"] = "diff --git a/x b/x\n"
        self.ready_env()
        first = self.reported()[1]
        second = self.reported()[1]
        patches = self.own().patches()
        self.assertEqual(len(patches), 2)
        self.assertIn(str(patches[0]), first)
        self.assertIn(f"1 earlier patch(es) kept in {self.own().out}, the latest {patches[0].name}", second)
        self.assertFalse(self.own().patch.exists())

    def test_a_missing_command_is_refused_before_docker_runs(self):
        os.environ.pop("SANDBOX_CMD", None)
        self.assertEqual(self.run_main(), 2)
        self.assertEqual(self.calls(), [])

    def test_a_run_fetches_then_runs_and_lists_the_files_it_copies(self):
        os.environ["SANDBOX_CMD"] = "make gates"
        self.ready_env()
        self.assertEqual(self.run_main(), 0)
        commands = [call[-1] for call in self.calls() if call[0] == "run"]
        self.assertEqual(commands, ["default", "/sandbox/inside.sh"])
        own = sandbox.Store.at(sandbox.store_root(os.environ)).checkout(self.checkout.resolve())
        self.assertIn(b"tracked", own.files.read_bytes().split(b"\0"))

    def test_a_failed_fetch_says_the_causes_of_the_command_that_failed(self):
        self.ready_env()
        os.environ.update(FAKE_FETCH_STEP="bun", FAKE_FETCH_STATUS="1")
        status, said = self.reported()
        self.assertEqual(status, 1)
        self.assertIn("the fetch exited 1: bun install --frozen-lockfile failed", said)
        self.assertNotIn("inside.sh", str(self.calls()))

    def test_an_environment_another_daemon_built_stops_the_run_before_the_fetch(self):
        path = self.ready_env(sandbox.recorded(DaemonId(id="daemon-b", host="unix:///var/run/docker.sock")))
        os.environ["FAKE_DOCKER_ID"] = "daemon-a"
        os.environ.pop("DOCKER_HOST", None)
        status, said = self.reported()
        self.assertEqual(status, 2)
        self.assertIn("built under the Docker daemon daemon-b (DOCKER_HOST=unix:///var/run/docker.sock), whose Nix "
                      "volume holds its tools, not under this one, daemon-a (DOCKER_HOST unset)", said)
        self.assertIn(f"run under the daemon that built it, with DOCKER_HOST=unix:///var/run/docker.sock, or delete "
                      f"{path} so that this daemon builds its own", said)
        self.assertEqual([call[0] for call in self.calls()], ["info"])

    def test_an_unknown_shell_is_refused(self):
        os.environ["SANDBOX_CMD"] = "true"
        self.assertEqual(self.run_main("--tools", "base"), 2)

    def test_kept_prints_where_the_runs_keep_the_build_folder(self):
        said = io.StringIO()
        with redirect_stdout(said):
            status = sandbox.main(["kept", "--root", str(self.checkout)])
        self.assertEqual((status, said.getvalue().strip()), (0, str(self.own().kept("build"))))
