import tempfile
import unittest
from pathlib import Path

from settings import Tools
from store import Store, store_root


class StoreTest(unittest.TestCase):
    def test_the_root_follows_an_absolute_xdg_cache_home_only(self):
        self.assertEqual(store_root({"XDG_CACHE_HOME": "/c"}), Path("/c/oxedi-sandbox"))
        self.assertEqual(store_root({"XDG_CACHE_HOME": "rel"}), Path.home() / ".cache" / "oxedi-sandbox")

    def test_each_checkout_gets_its_own_folder_named_after_it(self):
        store = Store.at(Path("/s"))
        one, two = store.checkout(Path("/a/oxedi")), store.checkout(Path("/b/oxedi"))
        self.assertNotEqual(one.root, two.root)
        self.assertTrue(one.root.name.startswith("oxedi-"))
        self.assertEqual(one.patch, one.root / "out" / "change.patch")
        self.assertEqual(one.fetch_step, one.root / "fetch" / "step")
        self.assertEqual(store.env_file(Tools.VIEWER, "k"), Path("/s/shared/env/viewer-k.sh"))

    def test_prepare_makes_the_kept_folders_and_records_the_checkout(self):
        with tempfile.TemporaryDirectory() as temp:
            own = Store.at(Path(temp)).checkout(Path("/a/oxedi"))
            own.prepare(Path("/a/oxedi"), ("target", "venv"))
            self.assertEqual(own.record.read_text(), "/a/oxedi")
            self.assertTrue(own.kept("target").is_dir() and own.kept("venv").is_dir() and own.out.is_dir())
            self.assertTrue(own.fetch.is_dir())
