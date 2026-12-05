import json
import pathlib
import unittest

from tools.packages.emit import emit
from tools.packages.guide import guide
from tools.packages.maps.model import Bounded, Unbounded
from tools.packages.maps.reader import read_map
from tools.packages.model import GuideOccurrence, GuideUsage

MAPS = pathlib.Path(__file__).parent / "maps"
REQUIRED, SITUATIONAL = GuideUsage.REQUIRED, GuideUsage.SITUATIONAL


def generated(name="qualified.xml"):
    return guide(read_map(MAPS / name))


def loop(package, name):
    return next(written for written in package.spec.loops if written.name == name)


def occurrence(occurrences, name):
    return next(said for said in occurrences if said.name == name)


class GuideTest(unittest.TestCase):
    def test_usage_and_repeat_are_written_per_loop_and_occurrence(self):
        package, _ = generated()
        self.assertEqual(
            [(said.name, said.usage, said.max) for said in package.spec.loops],
            [("1000A", REQUIRED, Bounded(1)), ("2000", SITUATIONAL, Unbounded()), ("2100", SITUATIONAL, Bounded(5))],
        )
        self.assertEqual(
            occurrence(package.spec.transaction, "beginning"), GuideOccurrence("beginning", REQUIRED, Bounded(1))
        )
        self.assertEqual(
            occurrence(loop(package, "2000").occurrences, "line_date"), GuideOccurrence("line_date", SITUATIONAL, Bounded(2))
        )
        self.assertEqual(str(package.header.id), "oxedi/guide/005010/998/X998A1")
        self.assertEqual([str(base) for base in package.header.bases], ["oxedi/transaction-set/005010/998"])

    def test_an_unbounded_repeat_writes_no_max(self):
        package, _ = generated()
        loops = json.loads(emit(package.header, package.spec))["spec"]["loops"]
        self.assertEqual(loops["2000"]["usage"], "situational")
        self.assertNotIn("max", loops["2000"])
        self.assertEqual(loops["2100"]["max"], 5)
        self.assertEqual(loops["1000A"]["occurrences"]["technical_contact"], {"usage": "required"})
        self.assertEqual(loops["1000A"]["occurrences"]["business_contact"], {"usage": "situational", "max": 1})

    def test_a_place_the_map_does_not_use_is_not_written(self):
        package, _ = generated()
        self.assertEqual(
            [said.name for said in package.spec.transaction],
            ["beginning", "sender_reference", "version_reference", "production_date"],
        )
