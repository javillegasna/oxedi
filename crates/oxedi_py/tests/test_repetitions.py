"""Elements that may repeat, as Python gets them: lists in pyarrow and in Polars."""

import datetime

import pandas as pd
import polars as pl
import pyarrow as pa
import pytest

import oxedi
from conftest import CORE_TESTS
from test_write import envelope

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


def automatic(result):
    """The tables of the read but its declared one, which cannot be written with them."""
    return {name: result.tables[name] for name in result.tables.keys() if name not in ("errors", "edges")}


@pytest.mark.parametrize(
    "form",
    [lambda table: table, pa.table, pl.DataFrame, lambda table: pa.table(table).to_pandas(types_mapper=pd.ArrowDtype)],
    ids=["oxedi", "pyarrow", "polars", "pandas"],
)
def test_the_lists_write_back_to_the_same_tables(spec, form):
    source = SAMPLE.replace(b"A^B*CLM", b"N*CLM")
    before = automatic(oxedi.parse(source, spec=spec, tables=oxedi.TableSet.ALL))
    written = oxedi.write({name: form(table) for name, table in before.items()}, envelope(), spec=spec)
    assert b"CTX*TESTCLAIM01:SVC02^TESTLINE02*20240102^20240103*N*CLM:5~" in written
    after = automatic(oxedi.parse(written, spec=spec, tables=oxedi.TableSet.ALL))
    for name in ("2100", "2100_demographics"):
        assert pa.table(after[name]).equals(pa.table(before[name]))


def written_contexts(spec, contexts):
    """The file written with `contexts` in the first row, a pyarrow array."""
    tables = automatic(oxedi.parse(SAMPLE.replace(b"A^B*CLM", b"N*CLM"), spec=spec, tables=oxedi.TableSet.ALL))
    table = pa.table(tables["2100"])
    at = table.schema.get_field_index("context_ctx01")
    column = pa.concat_arrays([contexts, pa.nulls(table.num_rows - 1, contexts.type)])
    return oxedi.write({**tables, "2100": table.set_column(at, "context_ctx01", column)}, envelope(), spec=spec)


def test_a_record_may_lack_a_component_and_an_empty_list_writes_nothing(spec):
    assert b"~CTX*A^B*20240102" in written_contexts(spec, pa.array([[{"ctx01_01": "A"}, {"ctx01_01": "B"}]]))
    assert b"~CTX**20240102" in written_contexts(spec, pa.array([[]], pa.list_(pa.struct([("ctx01_01", pa.string())]))))


@pytest.mark.parametrize(
    ("contexts", "found"),
    [
        (pa.array(["A"]), "Utf8"),
        (pa.array([["A"]]), "Utf8"),
        (pa.array([[{"ctx01_01": "A", "other": "B"}]]), "Struct"),
    ],
)
def test_a_list_the_column_cannot_hold_is_refused(spec, contexts, found):
    with pytest.raises(oxedi.WriteError, match=f'column "context_ctx01" row index 0: an Arrow {found}.* cannot hold'):
        written_contexts(spec, contexts)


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


def test_the_built_in_999_writes_back_byte_for_byte(acknowledgment):
    sent = oxedi.Envelope(
        sender_id="DEMOPAYER",
        receiver_id="DEMOSUBMITTER",
        date=datetime.date(2024, 3, 1),
        time=datetime.time(12, 0),
        usage_indicator="T",
        control_number=901,
        line_break=True,
    )
    read = oxedi.parse(acknowledgment, tables=oxedi.TableSet.ALL)
    written, _ = oxedi.write(read.tables, sent, spec=read.spec, allow_findings=True)
    assert written == acknowledgment
