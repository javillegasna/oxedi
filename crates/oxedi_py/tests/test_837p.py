"""The synthetic 837P fixtures: pyx12 finds nothing in them, oxedi finds
nothing in them either, and both put every segment in the same loops. The
fixture of hierarchy faults is where they report alike, or differ with a reason."""

import collections
import datetime
import io
import json
import re
import xml.etree.ElementTree as ET

import polars as pl
import pyarrow as pa
import pytest

pytest.importorskip("pyx12")

import pyx12.params
import pyx12.x12n_document

import oxedi
from oxedi.pyx12 import validate

from conftest import CORE_TESTS, FIXTURES_837P, FIXTURES_837P_FAULTS, path_837p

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


ENVELOPE = oxedi.Envelope(
    sender_id="DEMOSUBMITTER",
    receiver_id="DEMORECEIVER",
    date=datetime.date(2024, 3, 1),
    time=datetime.time(12, 0),
    usage_indicator="T",
)


def _every_table(name):
    return oxedi.parse(path_837p(name).read_bytes(), tables=oxedi.TableSet.ALL).tables


def _rewritten(name):
    """The file oxedi writes from the automatic tables of a fixture."""
    return oxedi.write(_every_table(name), ENVELOPE, allow_findings=True)


def _without_level_numbers(frames):
    """`frames` with HL01, HL02 and HL04 null in the table of every level."""
    null = pl.lit(None, dtype=pl.Binary)
    return frames | {
        level: frames[level].with_columns(
            null.alias(name) for name in frames[level].columns if re.search("_hl0[124]$", name)
        )
        for level in ("2000A", "2000B", "2000C")
    }


def _levels(data):
    return [s.strip() for s in data.decode("ascii").split("~") if s.strip().startswith("HL*")]


@pytest.mark.parametrize("name", FIXTURES_837P)
def test_pyx12_finds_nothing_in_each_837p_oxedi_writes(name):
    data, findings = _rewritten(name)
    assert findings == [], "\n".join(str(f) for f in findings)
    found = validate(data)
    assert found == [], "\n".join(str(f) for f in found)


def test_null_level_numbers_write_the_file_the_read_ones_do():
    tables = _every_table("two_billing_providers.837")
    frames = _without_level_numbers(tables.to_polars())
    assert frames["2000B"]["subscriber_hierarchical_level_hl01"].null_count() == 2
    data = oxedi.write(frames, ENVELOPE, spec=tables.spec)
    assert data == oxedi.write(tables, ENVELOPE)
    assert validate(data) == []


def test_a_deleted_subscriber_leaves_a_valid_file_once_the_level_numbers_are_null():
    tables = _every_table("two_subscribers.837")
    kept = {
        name: frame.filter(pl.col("2000B").ne_missing(1)) if "2000B" in frame.columns else frame
        for name, frame in tables.to_polars().items()
    }
    kept["2000B"] = kept["2000B"].filter(pl.col("row") != 1)
    with pytest.raises(oxedi.WriteError, match="this is level 2: write 2 "):
        oxedi.write(kept, ENVELOPE, spec=tables.spec)
    data = oxedi.write(_without_level_numbers(kept), ENVELOPE, spec=tables.spec)
    assert _levels(data) == ["HL*1**20*1", "HL*2*1*22*0"]
    assert validate(data) == []


@pytest.mark.parametrize("name", FIXTURES_837P_FAULTS)
def test_pyx12_finds_in_a_faulty_837p_oxedi_writes_what_it_finds_in_the_file(name):
    data, _ = _rewritten(name)
    found = [str(f) for f in validate(data)]
    assert found == [str(f) for f in validate(path_837p(name).read_bytes())]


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


KEY = b"oxedi-test-key-0"


def _column(result, table, column):
    return pa.table(result.tables[table]).column(column).to_pylist()


def test_every_table_of_an_837p_reads_with_table_set_all():
    data = path_837p("two_subscribers.837").read_bytes()
    result = oxedi.parse(data, tables=oxedi.TableSet.ALL)
    assert len(result.tables) == 54
    assert list(result.tables)[0] == "edges"
    assert _column(result, "2300", "claim_information_clm01") == [
        b"CLAIM0903A",
        b"CLAIM0903B",
        b"CLAIM0903C",
    ]
    assert _column(result, "2300", "2000C") == [None, 1, None]


def test_a_masked_automatic_table_holds_tokens():
    data = path_837p("two_subscribers.837").read_bytes()
    plain = oxedi.parse(data, tables=oxedi.TableSet.ALL)
    masked = oxedi.parse(data, tables=oxedi.TableSet.ALL, mask=oxedi.Mask(KEY))
    names = _column(masked, "2000B", "subscriber_name_nm103")
    assert all(re.fullmatch(rb"[0-9a-f]{16}", name) for name in names)
    assert names != _column(plain, "2000B", "subscriber_name_nm103")
    assert _column(masked, "2300", "claim_information_clm02") == [None] * 3
    for column in ("row", "2000B"):
        assert _column(masked, "2300", column) == _column(plain, "2300", column)


# What a masked text is: a token, or nothing where the file held nothing.
TOKEN = re.compile(rb"[0-9a-f]{16}|")


def test_a_masked_reading_of_every_table_shows_no_number_or_time_in_an_automatic_table():
    data = path_837p("two_subscribers.837").read_bytes()
    plain = oxedi.parse(data, tables=oxedi.TableSet.ALL)
    result = oxedi.parse(data, tables=oxedi.TableSet.ALL, mask=oxedi.Mask(KEY))
    schemas = result.spec.schema(which=oxedi.TableSet.ALL)
    shown = []
    for name in result.tables:
        # `parties` and `party_ids` are checked by test_a_masked_party_hides_name_and_id_by_its_role.
        if name in result.spec.tables() or name in ("parties", "party_ids"):
            continue
        table = pa.table(result.tables[name])
        for field in schemas[name]:
            # The row, the segment index and the references to the tables above stay as read.
            kept = field.name in {"row", "segment"} or b"oxedi.parent" in (field.metadata or {})
            clear = pa.types.is_integer(field.type) or pa.types.is_decimal(field.type) or pa.types.is_time(field.type)
            values = [value for value in table.column(field.name).to_pylist() if value is not None]
            if clear and not kept and values:
                shown.append(f"{name}.{field.name}")
            # Text is a token, never the value as read, but where the block shows a party.
            if pa.types.is_binary(field.type) and not kept:
                rows = enumerate(table.column(field.name).to_pylist())
                shown.extend(
                    f"{name}.{field.name}"
                    for row, value in rows
                    if value is not None and not TOKEN.fullmatch(value) and not _shown_by_block(plain, name, field.name, row)
                )
    assert shown == []


def _shown_by_block(plain, table, column, row):
    """Whether the party block shows `column` of `table` at `row`: an entity code or an id
    qualifier, or the name of a party whose entity code the block names as not the patient's."""
    occurrence, _, element = column.rpartition("_")
    if element in ("nm101", "nm108"):
        return True
    if element not in ("nm103", "nm104"):
        return False
    code = _column(plain, table, f"{occurrence}_nm101")[row]
    return code is not None and code.decode() in PROVIDER_CODES


# The roles of the party block that name the patient or a place of the patient.
BLOCKS = CORE_TESTS.parent / "specs" / "oxedi" / "blocks" / "005010.json"
# The roles the shipped party block marks as the patient's.
PATIENT_ROLES = {
    role["name"].encode()
    for role in json.loads(BLOCKS.read_text())["spec"]["blocks"]["party"]["roles"].values()
    if role.get("patient")
}
# The entity codes the shipped party block names as not the patient's.
PROVIDER_CODES = {
    code
    for code, role in json.loads(BLOCKS.read_text())["spec"]["blocks"]["party"]["roles"].items()
    if not role.get("patient")
}
PARTY_KEPT = ("loop", "row", "function", "of_loop", "of_row", "entity_code", "role", "id_qualifier", "id_kind")


def test_a_masked_party_hides_name_and_id_by_its_role():
    data = path_837p("two_subscribers.837").read_bytes()
    plain = oxedi.parse(data, tables=oxedi.TableSet.ALL)
    masked = oxedi.parse(data, tables=oxedi.TableSet.ALL, mask=oxedi.Mask(KEY))
    for column in PARTY_KEPT:
        assert _column(masked, "parties", column) == _column(plain, "parties", column)
    rows = pa.table(masked.tables["parties"]).to_pylist()
    hidden = [row for row in rows if row["role"] is None or row["role"] in PATIENT_ROLES]
    assert {row["role"] for row in hidden} & PATIENT_ROLES
    for row in hidden:
        for column in ("name", "first_name", "id"):
            assert row[column] is None or TOKEN.fullmatch(row[column]), (row["role"], column)
    assert any(row["name"] is not None for row in hidden)
    ids = pa.table(masked.tables["party_ids"]).to_pylist()
    patient = {(row["loop"], row["row"], row["function"]) for row in hidden}
    held = [row for row in ids if (row["loop"], row["row"], row["function"]) in patient]
    assert held
    assert all(row["id"] is None or TOKEN.fullmatch(row["id"]) for row in held)
    # The core's own test covers a subscriber's REF; the fixtures hold a provider's tax id.
    tax = [row for row in ids if row["id_kind"] == b"tax_id"]
    assert tax
    assert all(row["id"] not in (None, b"") and not TOKEN.fullmatch(row["id"]) for row in tax)
    # A name is masked as a name in `parties` and in the automatic tables alike.
    automatic = set(_column(masked, "2000B", "subscriber_name_nm103"))
    assert automatic and automatic <= {row["name"] for row in hidden}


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
