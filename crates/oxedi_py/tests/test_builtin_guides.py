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

# The sets whose built-ins have fixtures of their own.
WITH_FIXTURES = {"835", "837"}
ENVELOPE = oxedi.Envelope(
    sender_id="DEMOSENDER",
    receiver_id="DEMORECEIVER",
    date=datetime.date(2024, 1, 1),
    time=datetime.time(12, 0),
    usage_indicator="T",
)


def _guides() -> list[tuple[str, str, str]]:
    """The release, set and guide of each built-in with no fixture, from the ids of its packages."""
    ids = [json.loads(text)["package"]["id"].split("/") for text in Spec.builtin_packages()]
    keys = [tuple(id[2:]) for id in ids if id[1] == "guide"]
    return [key for key in keys if key[1] not in WITH_FIXTURES]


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


def test_oxedi_nests_the_guide_as_pyx12_does(spec):
    data = interchange(spec, ENVELOPE)
    assert_nested_as_pyx12(data, oxedi.parse(data))


def test_the_guide_writes_back_to_the_same_tables(spec):
    read = oxedi.parse(interchange(spec, ENVELOPE), tables=TableSet.ALL)
    data, _ = oxedi.write(read.tables, ENVELOPE, allow_findings=True)
    assert _held(oxedi.parse(data, tables=TableSet.ALL)) == _held(read)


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
