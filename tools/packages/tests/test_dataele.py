import pathlib
import unittest

from tools.packages.maps.dataele import DataElement, check, read_data_elements
from tools.packages.maps.errors import MapError
from tools.packages.maps.reader import read_map
from tools.packages.tests.helpers import raised_by

MAPS = pathlib.Path(__file__).parent / "maps"
LINE = '<data_ele ele_num="98" data_type="ID" min_len="2" max_len="{}" name="X"/>'


def broken(name, body):
    return raised_by(read_data_elements, name, f"<data_elements>{body}</data_elements>")


class DataElementTest(unittest.TestCase):
    def test_a_data_element_has_its_type_and_lengths(self):
        elements = read_data_elements(MAPS / "dataele.xml")
        self.assertEqual(elements["98"], DataElement("98", "Entity Code", "ID", 2, 3))
        self.assertEqual(sorted(elements), ["143", "234", "235", "480", "66", "93", "98"])
        with self.assertRaises(TypeError):
            elements["1"] = elements["98"]

    def test_a_data_element_with_a_bad_length_is_an_error(self):
        self.assertEqual(
            broken("bad_length.xml", '<data_ele ele_num="98" data_type="ID" min_len="two" max_len="3" name="X"/>'),
            'bad_length.xml · data_elements/data_ele/98/min_len · <min_len> is "two", not a number · '
            "write digits in <min_len>",
        )
        self.assertEqual(
            broken("inverted.xml", '<data_ele ele_num="98" data_type="ID" min_len="4" max_len="3" name="X"/>'),
            "inverted.xml · data_elements/data_ele/98 · min_len 4 is above max_len 3 · make min_len at most max_len",
        )

    def test_a_number_defined_twice_with_different_values_is_an_error(self):
        self.assertEqual(
            broken("twice.xml", LINE.format(3) + LINE.format(4)),
            "twice.xml · data_elements/data_ele/98 · the number is defined twice with different values · "
            "keep one definition",
        )

    def test_a_data_element_without_its_type_or_name_is_an_error(self):
        self.assertEqual(
            broken("no_type.xml", '<data_ele ele_num="98" min_len="2" max_len="3" name="X"/>'),
            "no_type.xml · data_elements/data_ele/98 · the data_type attribute is missing or empty · "
            "write the data_type attribute",
        )
        self.assertEqual(
            broken("no_name.xml", '<data_ele ele_num="98" data_type="ID" min_len="2" max_len="3"/>'),
            "no_name.xml · data_elements/data_ele/98 · the name attribute is missing or empty · "
            "write the name attribute",
        )

    def test_a_data_element_without_a_number_is_an_error(self):
        self.assertEqual(
            broken("no_number.xml", '<data_ele data_type="ID" min_len="2" max_len="3" name="X"/>'),
            "no_number.xml · data_elements/data_ele · the ele_num attribute is missing or empty · "
            "write the ele_num attribute",
        )

    def test_an_unknown_child_or_attribute_is_an_error(self):
        self.assertEqual(
            broken("child.xml", "<other/>"),
            "child.xml · data_elements/other · <other> is not a child of <data_elements> in the model · "
            "remove it, or teach the model: it knows data_ele",
        )
        self.assertEqual(
            broken("attribute.xml", '<data_ele ele_num="98" data_type="ID" min_len="2" max_len="3" name="X" x="1"/>'),
            'attribute.xml · data_elements/data_ele · attribute "x" of <data_ele> is not read by the model · '
            "remove it, or teach the model: it reads data_type, ele_num, max_len, min_len, name",
        )

    def test_a_file_with_another_root_is_an_error(self):
        self.assertEqual(
            raised_by(read_data_elements, "root.xml", "<codesets/>"),
            "root.xml · codesets · the root is <codesets>, not <data_elements> · give a pyx12 data element file",
        )

    def test_an_element_that_names_an_unknown_data_element_is_an_error(self):
        model = read_map(MAPS / "small.xml")
        elements = read_data_elements(MAPS / "dataele.xml")
        check(model, elements)  # the unused composite SVC02 names C001, which no file holds
        without = {k: v for k, v in elements.items() if k != "234"}
        with self.assertRaises(MapError) as raised:
            check(model, without)
        self.assertEqual(
            str(raised.exception),
            "small.xml · 999W1/GS_LOOP/ST_LOOP/2000/2100/SVC/SVC01-02 · "
            "data element 234 is not in the data element file · "
            "write a data element the file defines, or add it",
        )
