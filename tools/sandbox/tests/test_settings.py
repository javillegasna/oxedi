import unittest

from errors import SandboxError
from settings import GB, Daemon, DaemonId, Limits, Tools, command, limits

IDENTITY = DaemonId(id="daemon-a", host="")
DAEMON = Daemon(cpus=16, memory_bytes=20 * GB, identity=IDENTITY)


class LimitsTest(unittest.TestCase):
    def test_defaults_are_half_the_cpus_and_sixty_percent_of_the_memory(self):
        self.assertEqual(limits({}, DAEMON), Limits(cpus=8, memory_gb=12, timeout_s=3600, prune_days=7))

    def test_the_environment_overrides_each_default(self):
        env = {"SANDBOX_CPUS": "12", "SANDBOX_MEMORY": "4", "SANDBOX_TIMEOUT": "60", "SANDBOX_PRUNE_DAYS": "2"}
        self.assertEqual(limits(env, DAEMON), Limits(cpus=12, memory_gb=4, timeout_s=60, prune_days=2))

    def test_a_value_that_is_not_a_positive_number_is_refused_with_its_name(self):
        for value in ("", "0", "-1", "2.5", "many"):
            with self.subTest(value=value), self.assertRaisesRegex(SandboxError, "SANDBOX_CPUS="):
                limits({"SANDBOX_CPUS": value}, DAEMON)

    def test_more_than_the_daemon_has_is_refused_with_its_ceiling(self):
        with self.assertRaisesRegex(SandboxError, "SANDBOX_CPUS=17 is more than the Docker daemon's 16 CPUs"):
            limits({"SANDBOX_CPUS": "17"}, DAEMON)
        with self.assertRaisesRegex(SandboxError, "SANDBOX_MEMORY=21 .* 20 GB .* set SANDBOX_MEMORY to 20"):
            limits({"SANDBOX_MEMORY": "21"}, DAEMON)

    def test_a_small_daemon_still_gets_one_cpu_and_one_gb(self):
        self.assertEqual(limits({}, Daemon(cpus=1, memory_bytes=GB, identity=IDENTITY)).cpus, 1)
        self.assertEqual(limits({}, Daemon(cpus=1, memory_bytes=GB, identity=IDENTITY)).memory_gb, 1)


class DaemonIdTest(unittest.TestCase):
    def test_a_daemon_is_said_with_its_id_and_how_docker_host_reached_it(self):
        self.assertEqual(IDENTITY.said(), "daemon-a (DOCKER_HOST unset)")
        self.assertEqual(DaemonId(id="b", host="unix:///s").said(), "b (DOCKER_HOST=unix:///s)")


class InputsTest(unittest.TestCase):
    def test_tools_are_named_by_their_shell(self):
        self.assertIs(Tools.named("viewer"), Tools.VIEWER)
        with self.assertRaisesRegex(SandboxError, "default, viewer, wasm"):
            Tools.named("base")

    def test_an_empty_command_is_refused_naming_the_make_variable(self):
        self.assertEqual(command({"SANDBOX_CMD": " make gates "}, "SANDBOX_CMD", "CMD"), "make gates")
        with self.assertRaisesRegex(SandboxError, 'CMD is empty .* CMD="make gates"'):
            command({"SANDBOX_CMD": " "}, "SANDBOX_CMD", "CMD")
