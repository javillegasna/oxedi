import tempfile
import unittest
from pathlib import Path

import plan
from settings import Limits, Tools
from store import Store

LIMITS = Limits(cpus=1, memory_gb=1, timeout_s=1, prune_days=7)


def targets(container) -> dict[str, bool]:
    return {mount.target: mount.writable for mount in container.mounts}


class PlanTest(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.store = Store.at(Path(temp.name))

    def test_the_run_has_no_network_a_read_only_checkout_and_registry(self):
        request = plan.Request(Path("/c"), Tools.DEFAULT, "make gates")
        run = plan.run(request, self.store, Path("/env.sh"), LIMITS)
        self.assertFalse(run.network)
        mounts = targets(run)
        self.assertEqual((mounts["/src"], mounts[plan.CARGO_HOME], mounts["/work/target"]), (False, False, True))
        self.assertNotIn("/sandbox/node_modules", mounts)
        self.assertIn(("SANDBOX_CMD", "make gates"), run.env)

    def test_the_wasm_and_viewer_runs_share_the_built_extension(self):
        for tools in (Tools.WASM, Tools.VIEWER):
            run = plan.run(plan.Request(Path("/c"), tools, "x"), self.store, Path("/env.sh"), LIMITS)
            self.assertTrue(targets(run)["/work/build"])

    def test_a_container_name_holds_only_the_hash(self):
        run = plan.run(plan.Request(Path("/a b/my checkout"), Tools.DEFAULT, "x"), self.store, Path("/e"), LIMITS)
        self.assertRegex(run.name, "^oxedi-sandbox-[0-9a-f]{12}$")

    def test_the_viewer_fetch_has_the_network_and_writable_caches(self):
        request = plan.Request(Path("/c"), Tools.VIEWER, "x")
        fetch = plan.fetch(request, self.store, Path("/env.sh"), LIMITS)
        self.assertTrue(fetch.network)
        mounts = targets(fetch)
        self.assertEqual((mounts["/src"], mounts[plan.CARGO_HOME], mounts["/sandbox/node_modules"]), (False, True, True))
        self.assertTrue(mounts["/sandbox/fetch"])
        self.assertEqual(fetch.command, ("bash", "/sandbox/fetch.sh", "viewer"))
