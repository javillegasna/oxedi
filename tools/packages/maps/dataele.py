"""Reads pyx12's `dataele.xml` (type and lengths of every data element) and checks that every
element of a map names a data element that exists. The file is read through the map reader's
gate: an unknown child or attribute, or a missing value, is an error with its path."""

import pathlib
import xml.etree.ElementTree as ET
from collections.abc import Iterator, Mapping
from dataclasses import dataclass
from types import MappingProxyType

from .errors import MapError
from .model import ElementPlace, TransactionMap
from .places import places
from .refs import ref
from .reader import Where, children, number_of, parse_xml
from .syntax import Located


@dataclass(frozen=True, slots=True)
class DataElement:
    number: str
    name: str
    type: str
    min_length: int
    max_length: int


def required(value: str, what: str, where: Where) -> str:
    """`value` when it holds text; an absent or empty value is an error, not a default."""
    if not value:
        raise where.fail(f"{what} is missing or empty", f"write {what}")
    return value


def _length(node: ET.Element, attribute: str, where: Where) -> int:
    text = required(node.get(attribute, "").strip(), f"the {attribute} attribute", where)
    return number_of(text, attribute, where)


def _data_element(node: ET.Element, parent: Where) -> DataElement:
    where = parent.into("data_ele")
    children(node, frozenset(), where)
    number = required(node.get("ele_num", "").strip(), "the ele_num attribute", where)
    where = where.into(number)
    low = _length(node, "min_len", where)
    high = _length(node, "max_len", where)
    if low > high:
        raise where.fail(f"min_len {low} is above max_len {high}", "make min_len at most max_len")
    return DataElement(
        number,
        required(node.get("name", "").strip(), "the name attribute", where),
        required(node.get("data_type", "").strip(), "the data_type attribute", where),
        low,
        high,
    )


def read_data_elements(path: pathlib.Path) -> Mapping[str, DataElement]:
    """The data elements of `path` by number. A number written twice must agree with itself."""
    root = parse_xml(path)
    where = Where(path.name, (root.tag,))
    if root.tag != "data_elements":
        raise where.fail(f"the root is <{root.tag}>, not <data_elements>", "give a pyx12 data element file")
    found: dict[str, DataElement] = {}
    for node in children(root, frozenset({"data_ele"}), where).get("data_ele", []):
        element = _data_element(node, where)
        if found.setdefault(element.number, element) != element:
            raise where.into("data_ele").into(element.number).fail(
                "the number is defined twice with different values", "keep one definition"
            )
    return MappingProxyType(found)


def _leaves(place: ElementPlace, segment: str, path: tuple[int, ...]) -> Iterator[tuple[str, ElementPlace]]:
    """The element places that name a data element, each with its reference: a composite names
    `C003`, which the data element file does not hold, so its components are the ones looked up.
    A composite with no components (one a map does not use) has nothing to look up."""
    here = (*path, place.position)
    if not place.composite:
        yield ref(segment, *here), place
    for part in place.parts:
        yield from _leaves(part, segment, here)


def check(model: TransactionMap, data_elements: Mapping[str, DataElement]) -> None:
    """Raises `MapError` for the first element place whose data element is not defined."""
    for located in places(model):
        for name, place in _named(located):
            if place.data_element not in data_elements:
                raise _undefined(model, located, name, place)


def _named(located: Located) -> Iterator[tuple[str, ElementPlace]]:
    return (leaf for place in located.place.elements for leaf in _leaves(place, located.place.segment, ()))


def _undefined(model: TransactionMap, located: Located, name: str, place: ElementPlace) -> MapError:
    return MapError(
        model.source,
        (model.xid, *located.loop, located.place.segment, name),
        f"data element {place.data_element} is not in the data element file",
        "write a data element the file defines, or add it",
    )
