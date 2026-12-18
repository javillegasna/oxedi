"""``Spec.classification``: what a mask does with each column of a spec, and
who decided, as a table that agrees with a masked reading."""

import re

import pyarrow as pa
import pytest

import oxedi
from conftest import delimiters_for, read
from oxedi.edi_835_parser._patch import spec as edi_835_parser
from test_auto import builtin_837p
from test_spec import UNDERIVABLE, UNDERIVABLE_TEXT

KEY = b"oxedi-test-key-0"
TOKEN = re.compile(rb"[0-9a-f]{16}")


def rows(spec, which=oxedi.TableSet.DECLARED):
    return pa.table(spec.classification(which)).to_pylist()


def test_spec_classification_is_a_table():
    spec = oxedi.Spec.builtin()
    table = spec.classification()
    assert table.columns == ["table", "column", "type", "state", "kind", "by"]
    assert len(table) == sum(len(schema) for schema in spec.schema().values())
    trace = [row for row in rows(spec) if (row["table"], row["column"]) == (b"payments", b"trace_number")]
    assert [(row["state"], row["kind"], row["by"]) for row in trace] == [(b"masked", b"id", b"package")]


def test_edi_835_parser_has_no_unclassified_column():
    found = rows(edi_835_parser())
    assert found
    assert all(row["by"] != b"nobody" for row in found)


def test_classification_of_every_table_lists_parties_by_row():
    found = rows(builtin_837p(), oxedi.TableSet.ALL)
    parties = {(row["column"], row["state"], row["by"]) for row in found if row["table"] == b"parties"}
    for column in (b"name", b"first_name", b"id"):
        assert (column, b"by_row", b"row_codes") in parties
    assert (b"entity_code", b"clear", b"structure") in parties


def test_classification_of_every_table_raises_when_they_cannot_be_derived():
    with pytest.raises(oxedi.SpecError) as info:
        UNDERIVABLE.classification(oxedi.TableSet.ALL)
    assert str(info.value) == UNDERIVABLE_TEXT
    assert len(UNDERIVABLE.classification()) > 0


def test_edi_835_parser_classification_agrees_with_a_masked_reading(file_name):
    spec = edi_835_parser()
    states = {(row["table"].decode(), row["column"].decode()): row for row in rows(spec)}
    plain, masked = (
        oxedi.parse(read(file_name), spec=spec, delimiters=delimiters_for(file_name), mask=mask).tables
        for mask in (None, oxedi.Mask(KEY))
    )
    for name in plain:
        for column in plain[name].columns:
            row = states[(name, column)]
            before, after = (pa.table(tables[name]).column(column).to_pylist() for tables in (plain, masked))
            for was, now in zip(before, after, strict=True):
                if row["state"] == b"clear" or was in (None, b""):
                    assert now == was, (name, column)
                elif row["kind"] in (b"name", b"id"):
                    assert TOKEN.fullmatch(now) and now != was, (name, column)
                elif row["kind"] == b"date":
                    assert now == was.replace(month=1, day=1), (name, column)
                else:
                    assert now is None, (name, column)
