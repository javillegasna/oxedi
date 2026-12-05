"""Reads pyx12's `codes.xml`: the external code sets a map names, each by its id. The file is read
through the map reader's gate. A code set holds the codes of all its versions, each of at least one
code: a guide names the set, not a version."""

import pathlib
import xml.etree.ElementTree as ET
from collections.abc import Mapping
from types import MappingProxyType

from .dataele import required
from .reader import Where, children, parse_xml, text_of

_CODESET_TAGS = frozenset({"id", "name", "source", "data_ele", "version"})


def _codes(version: ET.Element, where: Where) -> frozenset[str]:
    where = where.into("version")
    codes = children(version, frozenset({"code"}), where).get("code", [])
    if not codes:
        raise where.fail("the version holds no code", "write at least one <code>")
    return frozenset(required((c.text or "").strip(), "a <code>", where.into("code")) for c in codes)


def _code_set(node: ET.Element, parent: Where) -> tuple[str, frozenset[str]]:
    where = parent.into("codeset")
    groups = children(node, _CODESET_TAGS, where)
    name = required(text_of(groups, "id", where), "the <id>", where)
    where = where.into(name)
    required(text_of(groups, "name", where), "the <name>", where)
    versions = groups.get("version", [])
    if not versions:
        raise where.fail("0 <version> children, wanted at least 1", "write a <version>")
    return name, frozenset().union(*(_codes(version, where) for version in versions))


def read_code_sets(path: pathlib.Path) -> Mapping[str, frozenset[str]]:
    """The codes of each `<codeset>` by its `<id>`."""
    root = parse_xml(path)
    where = Where(path.name, (root.tag,))
    if root.tag != "codesets":
        raise where.fail(f"the root is <{root.tag}>, not <codesets>", "give a pyx12 code set file")
    found: dict[str, frozenset[str]] = {}
    for node in children(root, frozenset({"codeset"}), where).get("codeset", []):
        name, codes = _code_set(node, where)
        if name in found:
            raise where.into("codeset").into(name).fail("the id is defined twice", "keep one code set")
        found[name] = codes
    return MappingProxyType(found)
