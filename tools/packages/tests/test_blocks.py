import json
import pathlib
import tempfile
import unittest

from tools.packages.blocks import read_blocks
from tools.packages.model import PackageError

HEADER = {"id": "oxedi/blocks/005010", "layers": ["blocks"]}


def read(blocks):
    """The blocks package of a file holding `blocks` as its spec's blocks."""
    with tempfile.TemporaryDirectory() as folder:
        path = pathlib.Path(folder) / "blocks.json"
        path.write_text(json.dumps({"package": HEADER, "spec": {"blocks": blocks}}))
        return read_blocks(path, {"005010"})


class BlocksTest(unittest.TestCase):
    def test_each_segment_of_a_forms_object_is_a_form_of_its_block(self):
        blocks = read({"party": {"forms": {"NM1": {}, "N1": {}}}, "other": {"forms": {"REF": {}}}})
        self.assertEqual(dict(blocks.forms), {"NM1": "party", "N1": "party", "REF": "other"})
        self.assertEqual(str(blocks.id), "oxedi/blocks/005010")

    def test_a_segment_two_blocks_take_is_refused(self):
        with self.assertRaises(PackageError) as raised:
            read({"party": {"forms": {"NM1": {}}}, "person": {"forms": {"NM1": {}}}})
        self.assertIn("the segment NM1 is a form of the blocks party and person", raised.exception.problem)

    def test_a_blocks_file_without_blocks_marks_nothing(self):
        blocks = read({})
        self.assertEqual(dict(blocks.forms), {})
        self.assertEqual(str(blocks.id), "oxedi/blocks/005010")

    def test_a_block_without_forms_is_refused(self):
        with self.assertRaises(PackageError) as raised:
            read({"party": {}})
        self.assertIn('its block "party" holds no "forms" object', raised.exception.problem)
        self.assertEqual(raised.exception.remedy, 'give the block "party" a "forms" object')

    def test_a_blocks_file_without_a_blocks_object_is_refused(self):
        with tempfile.TemporaryDirectory() as folder:
            path = pathlib.Path(folder) / "blocks.json"
            path.write_text(json.dumps({"package": HEADER, "spec": {}}))
            with self.assertRaises(PackageError) as raised:
                read_blocks(path, {"005010"})
        self.assertEqual(raised.exception.problem, 'it holds no "spec/blocks" object')
        self.assertEqual(raised.exception.remedy, 'give the spec a "blocks" object, one entry per block')
