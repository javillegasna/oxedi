import pyarrow as pa
import pytest

import oxedi
from conftest import parse_named, path_of

NAMES = ["adjustments", "claims", "payments", "provider_adjustments", "services", "edges"]


@pytest.fixture
def tables():
    return parse_named("emedny_sample.txt").tables


def test_keys_contains_and_columns(tables):
    assert tables.keys() == NAMES
    assert "claims" in tables
    assert "nope" not in tables
    assert (5 in tables) is False
    assert tables["claims"].columns[:5] == [
        "row",
        "segment",
        "payment",
        "charge_amount",
        "claim_id",
    ]


def test_an_unknown_table_names_the_tables(tables):
    with pytest.raises(KeyError) as info:
        tables["x"]
    assert info.value.args[0] == (
        'table "x" is not a table of the spec; its tables are '
        '"adjustments", "claims", "payments", "provider_adjustments", "services", "edges"'
    )


def test_render_is_the_tables_rendered_in_order(tables):
    assert tables.render() == "".join(tables[name].render() for name in tables.keys())


def test_reprs(tables):
    assert repr(tables) == (
        "Tables(adjustments: 4 rows, claims: 3 rows, payments: 1 rows, "
        "provider_adjustments: 0 rows, services: 10 rows, edges: 18 rows)"
    )
    assert repr(tables["claims"]) == "Table(name='claims', rows=3, columns=28)"


def test_edges_table_holds_each_instance_with_its_parent():
    edges = pa.table(oxedi.parse_file(path_of("multi_claim_sample.txt")).tables["edges"])
    assert edges.num_rows == 13
    lines = [
        (row["child_ordinal"], row["parent_loop"], row["parent_ordinal"])
        for row in edges.to_pylist()
        if row["child_loop"] == b"2110"
    ]
    assert lines == [(1, b"2100", 1), (2, b"2100", 1), (3, b"2100", 2), (4, b"2100", 2), (5, b"2100", 2)]
    assert [field.type for field in edges.schema] == [
        pa.binary(),
        pa.int64(),
        pa.binary(),
        pa.int64(),
        pa.binary(),
    ]
