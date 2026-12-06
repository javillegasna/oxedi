import os
import tempfile
import time
import unittest
from pathlib import Path

from errors import SandboxError
from lock import locked
from prune import DAY_S, clean_all, clean_checkout, prune
from store import Store


class PruneTest(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.base = Path(temp.name)
        self.store = Store.at(self.base / "store")
        self.now = time.time()

    def checkout(self, name: str, exists: bool = True, age_days: int = 0):
        path = self.base / name
        if exists:
            path.mkdir()
        own = self.store.checkout(path)
        own.prepare(path, ("target",))
        then = self.now - age_days * DAY_S
        os.utime(own.record, (then, then))
        return own

    def test_a_checkout_whose_worktree_is_gone_is_removed(self):
        keep, gone = self.checkout("keep"), self.checkout("gone", exists=False)
        self.assertEqual(prune(self.store, keep, 7, self.now), [gone.root])
        self.assertTrue(keep.root.is_dir())
        self.assertFalse(gone.root.exists())

    def test_a_checkout_unused_past_the_days_is_removed_but_never_the_running_one(self):
        keep, old = self.checkout("keep", age_days=30), self.checkout("old", age_days=8)
        fresh = self.checkout("fresh", age_days=6)
        self.assertEqual(prune(self.store, keep, 7, self.now), [old.root])
        self.assertTrue(keep.root.is_dir() and fresh.root.is_dir())

    def test_a_storage_holding_a_patch_outlives_its_worktree_until_unused(self):
        keep, gone = self.checkout("keep"), self.checkout("gone", exists=False)
        gone.kept_patch("1").write_text("diff")
        self.assertEqual(prune(self.store, keep, 7, self.now), [])
        self.assertEqual(prune(self.store, keep, 7, self.now + 8 * DAY_S), [gone.root])

    def test_a_stray_file_in_the_store_is_removed_without_a_crash(self):
        keep = self.checkout("keep")
        stray = self.store.checkouts / "stray"
        stray.write_text("x")
        self.assertEqual(prune(self.store, keep, 7, self.now), [stray])

    def test_a_checkout_another_run_holds_is_kept(self):
        keep, gone = self.checkout("keep"), self.checkout("gone", exists=False)
        with locked(gone.lock):
            self.assertEqual(prune(self.store, keep, 7, self.now), [])
        with locked(gone.lock), self.assertRaisesRegex(SandboxError, "in progress"):
            clean_checkout(gone, self.base / "gone")

    def test_a_link_is_removed_as_a_link_and_never_followed(self):
        keep = self.checkout("keep")
        outside = self.base / "outside"
        outside.mkdir()
        (outside / "precious").write_text("kept")
        link = self.store.checkouts / "link"
        link.symlink_to(outside)
        self.assertEqual(prune(self.store, keep, 7, self.now), [link])
        self.assertEqual((outside / "precious").read_text(), "kept")

    def test_clean_all_refuses_a_store_that_is_a_link(self):
        self.store.root.mkdir(parents=True)
        linked = Store.at(self.base / "linked")
        linked.root.symlink_to(self.store.root)
        with self.assertRaisesRegex(SandboxError, "symbolic link"):
            clean_all(linked)
        clean_all(self.store)
        self.assertFalse(self.store.root.exists())
