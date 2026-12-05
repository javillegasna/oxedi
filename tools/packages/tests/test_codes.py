import pathlib
import tempfile
import unittest

from tools.packages.maps.codes import read_code_sets
from tools.packages.tests.helpers import raised_by

MAPS = pathlib.Path(__file__).parent / "maps"
HEAD = "<id>places</id><name>Places</name>"


def broken(name, body):
    return raised_by(read_code_sets, name, f"<codesets>{body}</codesets>")


def code_set(inside):
    return f"<codeset>{inside}</codeset>"


class CodeSetTest(unittest.TestCase):
    def test_a_code_set_is_read_by_name(self):
        sets = read_code_sets(MAPS / "codes.xml")
        self.assertEqual(
            dict(sets), {"places": frozenset({"NORTH", "SOUTH"}), "colors": frozenset({"RED"})}
        )
        with self.assertRaises(TypeError):
            sets["x"] = frozenset()

    def test_a_code_set_without_codes_or_with_an_empty_code_is_an_error(self):
        self.assertEqual(
            broken("none.xml", code_set(HEAD + "<version/>")),
            "none.xml · codesets/codeset/places/version · the version holds no code · write at least one <code>",
        )
        self.assertEqual(
            broken("empty.xml", code_set(HEAD + "<version><code> </code></version>")),
            "empty.xml · codesets/codeset/places/version/code · "
            "a <code> is missing or empty · write a <code>",
        )

    def test_a_code_set_without_its_id_or_name_is_an_error(self):
        self.assertEqual(
            broken("no_id.xml", code_set("<name>N</name><version><code>A</code></version>")),
            "no_id.xml · codesets/codeset · 0 <id> children, wanted 1 · write one <id>",
        )
        self.assertEqual(
            broken("no_name.xml", code_set("<id>places</id><version><code>A</code></version>")),
            "no_name.xml · codesets/codeset/places · 0 <name> children, wanted 1 · write one <name>",
        )

    def test_a_code_set_with_two_versions_holds_their_union(self):
        versions = "<version><code>A</code><code>B</code></version><version><code>B</code><code>C</code></version>"
        with tempfile.TemporaryDirectory() as folder:
            path = pathlib.Path(folder) / "versions.xml"
            path.write_text(f"<codesets>{code_set(HEAD + versions)}</codesets>")
            self.assertEqual(dict(read_code_sets(path)), {"places": frozenset({"A", "B", "C"})})

    def test_a_code_set_without_a_version_is_an_error(self):
        self.assertEqual(
            broken("versionless.xml", code_set(HEAD)),
            "versionless.xml · codesets/codeset/places · 0 <version> children, wanted at least 1 · write a <version>",
        )

    def test_an_id_defined_twice_is_an_error(self):
        one = code_set(HEAD + "<version><code>A</code></version>")
        self.assertEqual(
            broken("twice.xml", one + one),
            "twice.xml · codesets/codeset/places · the id is defined twice · keep one code set",
        )

    def test_an_unknown_child_or_root_is_an_error(self):
        self.assertEqual(
            broken("child.xml", code_set(HEAD + "<bogus/><version><code>A</code></version>")),
            "child.xml · codesets/codeset/bogus · <bogus> is not a child of <codeset> in the model · "
            "remove it, or teach the model: it knows data_ele, id, name, source, version",
        )
        self.assertEqual(
            raised_by(read_code_sets, "root.xml", "<data_elements/>"),
            "root.xml · data_elements · the root is <data_elements>, not <codesets> · give a pyx12 code set file",
        )
