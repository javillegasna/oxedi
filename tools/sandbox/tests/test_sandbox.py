import os

import sandbox
from tests.fake import FakeDockerTest
from tests.test_checkout import repo


class SandboxTest(FakeDockerTest):
    def setUp(self):
        super().setUp()
        os.environ["XDG_CACHE_HOME"] = str(self.temp / "cache")
        self.checkout = repo(self.temp / "checkout")

    def run_main(self, *args: str) -> int:
        return sandbox.main(["run", "--root", str(self.checkout), *args])

    def test_a_missing_command_is_refused_before_docker_runs(self):
        os.environ.pop("SANDBOX_CMD", None)
        self.assertEqual(self.run_main(), 2)
        self.assertEqual(self.calls(), [])

    def test_a_run_fetches_then_runs_and_lists_the_files_it_copies(self):
        os.environ["SANDBOX_CMD"] = "make gates"
        env_file = self.temp / "cache" / "oxedi-sandbox" / "shared" / "env"
        env_file.mkdir(parents=True)
        (env_file / f"default-{sandbox.flake_key(self.checkout)}.sh").write_text("")
        self.assertEqual(self.run_main(), 0)
        commands = [call[-1] for call in self.calls() if call[0] == "run"]
        self.assertEqual(commands, ["default", "/sandbox/inside.sh"])
        own = sandbox.Store.at(sandbox.store_root(os.environ)).checkout(self.checkout.resolve())
        self.assertIn(b"tracked", own.files.read_bytes().split(b"\0"))

    def test_an_unknown_shell_is_refused(self):
        os.environ["SANDBOX_CMD"] = "true"
        self.assertEqual(self.run_main("--tools", "base"), 2)
