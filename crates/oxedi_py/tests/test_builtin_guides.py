"""Every built-in guide with no fixture of its own, over a synthetic interchange that holds each of
its loops once: oxedi reads it, nests it as pyx12 does and writes it back to the same tables."""

import datetime
import json

import pyarrow as pa
import pytest

pytest.importorskip("pyx12")

import oxedi
from oxedi import Spec, TableSet
from oxedi.pyx12 import validate

from conftest import FIXTURES_GUIDES, path_guide
from loop_tree import assert_nested_as_pyx12
from synthetic import interchange

# The built-ins with fixtures of their own, each by its set and guide.
WITH_FIXTURES = {("835", "X221A1"), ("835", "X091A1"), ("837", "X222A1")}
ENVELOPE = oxedi.Envelope(
    sender_id="DEMOSENDER",
    receiver_id="DEMORECEIVER",
    date=datetime.date(2024, 1, 1),
    time=datetime.time(12, 0),
    usage_indicator="T",
)
# Where pyx12's map cannot place a loop the guide holds, by set and guide: the (parent, loop) the
# comparison with pyx12 leaves out. Its 837I map puts the patient level (2000C, position 0200)
# before the subscriber's claims (2300, position 1300), so it finds no patient level after a
# subscriber's own claim; oxedi reads that file by the levels' parent ids.
NOT_PLACED_BY_PYX12 = {("837", "X223A2"): frozenset({("2000B", "2300")})}


def _guides() -> list[tuple[str, str, str]]:
    """The release, set and guide of each built-in with no fixture, from the ids of its packages."""
    ids = [json.loads(text)["package"]["id"].split("/") for text in Spec.builtin_packages()]
    keys = [tuple(id[2:]) for id in ids if id[1] == "guide"]
    return [key for key in keys if key[1:] not in WITH_FIXTURES]


GUIDES = _guides()


@pytest.fixture(params=GUIDES, ids="-".join)
def spec(request) -> Spec:
    release, transaction, guide = request.param
    version, transaction = getattr(oxedi.Version, f"V{release[2:]}"), getattr(oxedi.TransactionSet, f"T{transaction}")
    return Spec.builtin(version, transaction, guide)


def _held(result) -> dict[str, list[dict]]:
    return {name: pa.table(result.tables[name]).to_pylist() for name in result.tables}


def test_a_file_of_the_guide_chooses_its_built_in(spec):
    assert oxedi.parse(interchange(spec, ENVELOPE)).spec.to_json() == spec.to_json()


def test_every_loop_of_the_guide_is_read(spec):
    result = oxedi.parse(interchange(spec, ENVELOPE), tables=TableSet.ALL)
    document = result.document
    paths = document.loop_paths(result.spec, range(len(document)))
    assert {loop for path in paths for loop, _ in path} == set(spec.loops())
    held = _held(result)
    assert [name for name in spec.loops() if name in held and not held[name]] == []


def test_oxedi_nests_the_guide_as_pyx12_does(spec, request):
    left_out = NOT_PLACED_BY_PYX12.get(request.node.callspec.params["spec"][1:], frozenset())
    data = interchange(spec, ENVELOPE, left_out)
    assert_nested_as_pyx12(data, oxedi.parse(data))


def test_the_guide_writes_back_to_the_same_tables(spec):
    read = oxedi.parse(interchange(spec, ENVELOPE), tables=TableSet.ALL)
    data, _ = oxedi.write(read.tables, ENVELOPE, allow_findings=True)
    assert _held(oxedi.parse(data, tables=TableSet.ALL)) == _held(read)


def test_the_837_with_no_guide_is_the_837p():
    professional = Spec.builtin(transaction=oxedi.TransactionSet.T837, guide="X222A1").to_json()
    assert Spec.builtin(transaction=oxedi.TransactionSet.T837).to_json() == professional
    assert Spec.builtin(oxedi.Version.V5010, oxedi.TransactionSet.T837).to_json() == professional
    assert Spec.builtin(transaction=oxedi.TransactionSet.T837, guide="X223A2").to_json() != professional
    older = Spec.builtin(transaction=oxedi.TransactionSet.T837, guide="X098A1").to_json()
    assert Spec.builtin(oxedi.Version.V4010, oxedi.TransactionSet.T837).to_json() == older


@pytest.mark.parametrize("guide", ["X096A1", "X097A1", "X098A1"])
def test_a_location_number_of_a_4010_billing_provider_is_its_secondary_identification(guide):
    # The maps list REF01 LU for the card information of 2010AA too; pyx12 reads it as the first place.
    spec = Spec.builtin(oxedi.Version.V4010, oxedi.TransactionSet.T837, guide)
    data = interchange(spec, ENVELOPE)
    provider = data.index(b"~", data.index(b"~N4*", data.index(b"NM1*85*")) + 1) + 1
    result = oxedi.parse(data[:provider] + b"REF*LU*DEMO1~" + data[provider:], tables=TableSet.ALL)
    held = _held(result)
    places = {table + "." + column for table, rows in held.items() for row in rows for column, value in row.items() if value == b"LU"}
    assert places and all("secondary_identification" in place for place in places), places
    assert [str(found) for found in result.diagnostics if b"LU" in str(found).encode()] == []


@pytest.mark.parametrize("name", FIXTURES_GUIDES)
def test_neither_oxedi_nor_pyx12_finds_anything_in_a_guide_fixture(name):
    data = path_guide(name).read_bytes()
    assert [str(found) for found in [*oxedi.parse(data).diagnostics, *validate(data)]] == []


def test_a_999_gives_each_error_with_its_context():
    result = oxedi.parse(path_guide("acknowledgment_5010.999").read_bytes(), tables=TableSet.ALL)
    held = _held(result)
    assert [row["transaction_set_response_trailer_ik501"] for row in held["2000"]] == [b"R", b"A"]
    assert [row["error_identification_ik301"] for row in held["2100"]] == [b"CLM"]
    assert [row["business_unit_identifier_ctx01"] for row in held["2100"]] == [
        [{"ctx01_01": b"CLM01", "ctx01_02": b"TESTCLAIM01"}]
    ]
