import pyarrow as pa
import pytest

import oxedi
from conftest import parse_named, path_of, read

NAMES = ["adjustments", "claims", "payments", "provider_adjustments", "services", "edges"]

# The automatic tables of the 835 5010 spec, in name order, after the declared ones, then `parties` and `party_ids`.
AUTOMATIC = [
    "1000A_additional_payer_identification",
    "1000A_payer_technical_contact_information",
    "1000B_payee_additional_identification",
    "2000",
    "2100",
    "2100_claim_adjustment",
    "2100_claim_contact_information",
    "2100_claim_supplemental_information",
    "2100_claim_supplemental_information_quantity",
    "2100_other_claim_related_identification",
    "2100_rendering_provider_identification",
    "2100_statement_from_or_to_date",
    "2110",
    "2110_health_care_remark_codes",
    "2110_healthcare_policy_identification",
    "2110_rendering_provider_information",
    "2110_service_adjustment",
    "2110_service_date",
    "2110_service_identification",
    "2110_service_supplemental_amount",
    "2110_service_supplemental_quantity",
    "group",
    "interchange",
    "transaction",
    "transaction_provider_adjustment",
    "parties",
    "party_ids",
]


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
    listed = ", ".join(f'"{name}"' for name in NAMES + AUTOMATIC)
    assert info.value.args[0] == f'table "x" is not a table of the spec; its tables are {listed}'


def test_a_reading_holds_the_declared_tables_unless_asked():
    data = read("emedny_sample.txt")
    declared = oxedi.parse(data)
    assert list(declared.tables) == NAMES
    with pytest.raises(KeyError) as info:
        declared.tables["2100"]
    assert info.value.args[0] == (
        'table "2100" is not in this reading: it is an automatic table; '
        "parse with tables=TableSet.ALL to read it"
    )
    every = oxedi.parse(data, tables=oxedi.TableSet.ALL)
    assert list(every.tables) == NAMES + AUTOMATIC
    assert len(every.tables) == 33
    assert len(every.tables["2100"]) > 0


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
