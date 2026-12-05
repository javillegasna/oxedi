"""The synthetic 837P fixtures: pyx12 finds nothing in them, oxedi finds
nothing in them either, and both put every segment in the same loops. The
fixture of hierarchy faults is where they report alike, or differ with a reason."""

import collections
import io
import xml.etree.ElementTree as ET

import pytest

pytest.importorskip("pyx12")

import pyx12.params
import pyx12.x12n_document

import oxedi
from oxedi.pyx12 import validate

from conftest import FIXTURES_837P, FIXTURES_837P_FAULTS, path_837p

# pyx12's names of the envelope loops, as oxedi names them.
ENVELOPES = {"ISA_LOOP": "interchange", "GS_LOOP": "group", "ST_LOOP": "transaction"}
# pyx12's wrappers of the tables of a transaction, which name no loop of the guide.
TABLES = {"HEADER", "DETAIL", "FOOTER"}


def _pyx12_paths(data):
    """Each segment pyx12 reads, in order, as its id and its enclosing loops,
    outermost first, from pyx12's XML rendering. A loop is its id and its
    1-based ordinal among the loops of that id from the start of the file:
    pyx12 writes one element per loop instance."""
    xml = io.StringIO()
    pyx12.x12n_document.x12n_document(
        param=pyx12.params.ParamsBase(),
        src_file=io.StringIO(data.decode("ascii")),
        fd_997=None,
        fd_html=None,
        fd_xmldoc=xml,
    )
    found = []
    counts = collections.Counter()

    def walk(node, loops):
        for child in node:
            if child.tag == "loop":
                loop = child.get("id")
                counts[loop] += 1
                walk(child, loops + [(loop, counts[loop])])
            elif child.tag == "seg":
                found.append((child.get("id"), loops))

    walk(ET.fromstring(xml.getvalue()), [])
    return found


@pytest.mark.parametrize("name", FIXTURES_837P)
def test_pyx12_finds_nothing_in_each_837p_fixture(name):
    findings = validate(path_837p(name).read_bytes())
    assert findings == [], "\n".join(str(f) for f in findings)


@pytest.mark.parametrize("name", FIXTURES_837P)
def test_oxedi_finds_nothing_in_each_837p_fixture(name):
    diagnostics = oxedi.parse(path_837p(name).read_bytes()).diagnostics
    assert diagnostics == [], "\n".join(str(d) for d in diagnostics)


@pytest.mark.parametrize("name", FIXTURES_837P + FIXTURES_837P_FAULTS)
def test_oxedi_nests_each_837p_segment_as_pyx12_does(name):
    data = path_837p(name).read_bytes()
    result = oxedi.parse(data)
    document = result.document
    read = _pyx12_paths(data)
    # The line break after the last terminator is a segment of its own, with no id.
    indexes = [i for i in range(len(document)) if bytes(document[i].id)]
    assert [segment_id for segment_id, _ in read] == [
        bytes(document[i].id).decode("ascii") for i in indexes
    ], "pyx12 and oxedi split the file into different segments"
    # The segments of a transaction's tables: from BHT to the one before SE.
    body = [
        (indexes[n], loops)
        for n, (_, loops) in enumerate(read)
        if TABLES & {loop for loop, _ in loops}
    ]
    assert body, "pyx12 placed no segment in a transaction"
    expected = [
        [(ENVELOPES.get(loop, loop), ordinal) for loop, ordinal in loops if loop not in TABLES]
        for _, loops in body
    ]
    paths = document.loop_paths(result.spec, [index for index, _ in body])
    assert paths == expected


# What pyx12 calls the two hierarchy faults oxedi reports as its own rules.
PYX12_RULES = {
    "SEG_8_hl_count_mismatch": "HierarchyIdOutOfSequence",
    "SEG_8_hl_invalid_parent": "HierarchyParentMismatch",
}
ID, PARENT = "HierarchyIdOutOfSequence", "HierarchyParentMismatch"
PREVIOUS_OR_ITS_ANCESTOR = "pyx12 accepts the previous level or one of that level's ancestors as the parent"
# Findings only oxedi reports, with why: pyx12 accepts or names the fault otherwise.
ONLY_OXEDI = {
    ("0003", "HL*4*2*22*0", PARENT): PREVIOUS_OR_ITS_ANCESTOR,
    ("0004", "HL*3*1*23*0", PARENT): PREVIOUS_OR_ITS_ANCESTOR,
    ("0009", "HL*3*1*20*1", PARENT): "pyx12 reports a pointer on a top level as an element marked not used (I10)",
}
# Findings only pyx12 reports, with why.
ONLY_PYX12 = {
    key: "pyx12 compares a parent pointer with its own count, not with the parent's written id"
    for key in (
        ("0007", "HL*4*3*22*1", PARENT),
        ("0007", "HL*5*4*23*0", PARENT),
        ("0008", "HL*6*5*23*0", PARENT),
    )
}


def _keyed(findings, data):
    """Each finding as (ST02 of its transaction, its segment's text, its rule); a rule
    pyx12 names with a code of its own keeps the code."""
    pieces = [piece.strip() for piece in data.decode("ascii").split("~")]
    keyed = []
    for finding in findings:
        text = pieces[finding.segment]
        start = max(i for i in range(finding.segment + 1) if pieces[i].startswith("ST*"))
        rule = PYX12_RULES.get(finding.code, finding.code or finding.kind)
        keyed.append((pieces[start].split("*")[2], text, rule))
    return keyed


def test_oxedi_and_pyx12_report_the_hierarchy_faults_alike():
    data = path_837p("hierarchy_faults.837").read_bytes()
    diagnostics = oxedi.parse(data).diagnostics
    assert {d.kind for d in diagnostics} <= {ID, PARENT}
    oxedi_found = set(_keyed(diagnostics, data))
    pyx12_found = set(_keyed(validate(data), data))
    hierarchy = {key for key in pyx12_found if key[2] in {ID, PARENT}}
    assert pyx12_found - hierarchy == {("0009", "HL*3*1*20*1", "I10")}
    assert hierarchy & oxedi_found == {
        ("0001", "HL*4*9*22*0", PARENT),
        ("0002", "HL*5*2*23*0", PARENT),
        ("0005", "HL*5*1*22*0", ID),
        ("0006", "HL*A*1*22*0", ID),
        ("0007", "HL*3**20*1", ID),
        ("0007", "HL*4*3*22*1", ID),
        ("0007", "HL*5*4*23*0", ID),
        ("0008", "HL*5*1*22*1", ID),
        ("0008", "HL*6*5*23*0", ID),
    }
    assert oxedi_found - hierarchy == set(ONLY_OXEDI), "differences, with their reasons: " + str(ONLY_OXEDI)
    assert hierarchy - oxedi_found == set(ONLY_PYX12), "differences, with their reasons: " + str(ONLY_PYX12)
