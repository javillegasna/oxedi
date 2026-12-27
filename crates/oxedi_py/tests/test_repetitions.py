"""Elements that may repeat, as Python gets them: lists in pyarrow and in Polars."""

import datetime

import polars as pl
import pyarrow as pa
import pytest

import oxedi
from conftest import CORE_TESTS

DATA = CORE_TESTS / "repetitions"
SAMPLE = (DATA / "sample.txt").read_bytes()
CONTEXTS = [
    [{"ctx01_01": b"TESTCLAIM01", "ctx01_02": b"SVC02"}, {"ctx01_01": b"TESTLINE02", "ctx01_02": None}],
    [{"ctx01_01": b"TESTCLAIM02", "ctx01_02": None}],
    None,
    [
        {"ctx01_01": b"A", "ctx01_02": None},
        {"ctx01_01": b"", "ctx01_02": None},
        {"ctx01_01": b"B", "ctx01_02": b"C"},
    ],
]
DATES = [[datetime.date(2024, 1, 2), datetime.date(2024, 1, 3)], None, None, [datetime.date(2024, 1, 4), None]]


@pytest.fixture(scope="module")
def spec():
    return oxedi.Spec.from_packages((DATA / "package.json").read_text(), oxedi.Spec.builtin_packages())


def test_pyarrow_gets_a_list_of_records_and_a_list_of_values(spec):
    errors = pa.table(oxedi.parse(SAMPLE, spec=spec).tables["errors"])
    record = pa.struct([("ctx01_01", pa.binary()), ("ctx01_02", pa.binary())])
    assert errors.schema.field("contexts").type == pa.list_(record)
    assert errors.schema.field("dates").type == pa.list_(pa.date32())
    errors.validate(full=True)
    assert errors["contexts"].to_pylist() == CONTEXTS
    assert errors["dates"].to_pylist() == DATES


def test_polars_gets_the_same_lists(spec):
    errors = pl.DataFrame(oxedi.parse(SAMPLE, spec=spec).tables["errors"])
    record = pl.Struct({"ctx01_01": pl.Binary, "ctx01_02": pl.Binary})
    assert errors.schema["contexts"] == pl.List(record)
    assert errors.schema["dates"] == pl.List(pl.Date)
    assert errors["contexts"].to_list() == CONTEXTS
    assert errors["dates"].to_list() == DATES


def test_the_automatic_tables_and_the_schema_have_the_lists(spec):
    tables = oxedi.parse(SAMPLE, spec=spec, tables=oxedi.TableSet.ALL).tables
    codes = pa.table(tables["2100_demographics"])
    assert codes["dmg01"].to_pylist() == [[b"A", b"B"], [b"C"]]
    schema = spec.schema(oxedi.TableSet.ALL)["2100"]
    assert schema.field("context_ctx01").type == pa.table(tables["2100"]).schema.field("context_ctx01").type


def test_a_mask_hides_a_marked_list_and_shows_a_clear_one(spec):
    mask = oxedi.Mask(b"a key of sixteen bytes or more")
    errors = pa.table(oxedi.parse(SAMPLE, spec=spec, mask=mask).tables["errors"])
    assert errors["contexts"].null_count == 4
    assert errors["dates"].to_pylist() == DATES


@pytest.fixture(params=["X231A1", "X231"])
def acknowledgment(request):
    """A 999 of the guide whose CTX01 repeats."""
    return (DATA / "context_5010.999").read_bytes().replace(b"X231A1~", request.param.encode() + b"~")


def test_the_built_in_999_reads_a_repeated_context_as_a_list(acknowledgment):
    result = oxedi.parse(acknowledgment, tables=oxedi.TableSet.ALL)
    assert pa.table(result.tables["2100"])["business_unit_identifier_ctx01"].to_pylist() == [
        [{"ctx01_01": b"CLM01", "ctx01_02": b"TESTCLAIM01"}, {"ctx01_01": b"SVC02", "ctx01_02": b"TESTLINE02"}]
    ]
    # The guide's own list has no SVC02; nothing says the composite holds too many components.
    assert [(found.kind, found.datum) for found in result.diagnostics] == [("CodeNotInList", b"SVC02")]
