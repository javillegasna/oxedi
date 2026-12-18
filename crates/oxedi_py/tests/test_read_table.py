"""``oxedi.read_table``: one table of a file read alone, as ``read_835`` reads it."""

import pyarrow as pa
import pytest

import oxedi
from conftest import delimiters_for, path_837p, read
from test_auto import PROFESSIONAL, refused

SAMPLE = read("balanced_5010_sample.txt")
KEY = b"oxedi-test-key-0"


def alone(name, data=SAMPLE, **options):
    return pa.table(oxedi.read_table(data, name, **options))


def test_each_table_alone_equals_that_table_of_parse(file_name):
    delimiters = delimiters_for(file_name)
    data = read(file_name)
    whole = oxedi.parse(data, delimiters=delimiters, tables=oxedi.TableSet.ALL)
    for name in whole.tables:
        assert alone(name, data, delimiters=delimiters) == pa.table(whole.tables[name]), name


def test_an_automatic_table_is_read_alone():
    declared = oxedi.parse(SAMPLE).tables.keys()
    every = oxedi.parse(SAMPLE, tables=oxedi.TableSet.ALL)
    automatic = [name for name in every.tables if name not in declared]
    assert automatic
    for name in automatic:
        table = oxedi.read_table(SAMPLE, name)
        assert (table.name, pa.table(table)) == (name, pa.table(every.tables[name]))


def test_a_masked_table_alone_equals_that_table_of_a_masked_parse():
    whole = oxedi.parse(SAMPLE, mask=oxedi.Mask(KEY)).tables["claims"]
    assert alone("claims", mask=oxedi.Mask(KEY)) == pa.table(whole)
    assert "raw" not in alone("segments", mask=oxedi.Mask(KEY)).column_names


@pytest.mark.parametrize("version", oxedi.Version.all(), ids=lambda version: str(version))
def test_a_spec_table_of_another_transaction_set_is_refused_with_the_text_of_parse(version):
    with pytest.raises(oxedi.ParseError) as info:
        oxedi.read_table(PROFESSIONAL, "claims", spec=oxedi.Spec.builtin(version))
    assert str(info.value) == refused(version)


def test_the_file_table_of_an_837_names_the_built_in_that_read_it():
    rows = alone("file", path_837p("subscriber_claims.837").read_bytes()).to_pylist()
    assert [(row["spec_version"], row["transaction_set"]) for row in rows] == [(b"5010", b"837")]
    given = alone("file", spec=oxedi.Spec.builtin(oxedi.Version.V4010)).to_pylist()
    assert given[0]["spec_version"] == b"4010"


@pytest.mark.parametrize(("first", "count"), [(0, 1), (17, 3), (5, 0), (10_000, 2)])
def test_a_segment_range_gives_the_rows_of_its_segments(first, count):
    chosen = oxedi.SegmentRange(first, count)
    for name in ("segments", "elements"):
        every = alone(name).to_pylist()
        ranged = alone(name, segment_range=chosen).to_pylist()
        assert ranged == [row for row in every if first <= row["segment"] < first + count], name


def test_a_segment_range_is_a_value():
    chosen = oxedi.SegmentRange(24, 1)
    assert (chosen.first, chosen.count, repr(chosen)) == (24, 1, "SegmentRange(first=24, count=1)")
    assert chosen == oxedi.SegmentRange(24, 1) and hash(chosen) == hash(oxedi.SegmentRange(24, 1))
    assert repr(oxedi.SegmentRangeAuto.EVERY_SEGMENT) == "SegmentRangeAuto.EVERY_SEGMENT"


@pytest.mark.parametrize(
    ("first", "count", "text"),
    [
        (-1, 1, "first must be a whole number from 0 to 18446744073709551615, the 0-based index of the first segment; found -1"),
        (0, -2, "count must be a whole number from 0 to 18446744073709551615, how many segments, the first included; found -2"),
        (2**64, 1, "first must be a whole number from 0 to 18446744073709551615, the 0-based index of the first segment; found 18446744073709551616"),
    ],
    ids=["negative-first", "negative-count", "past-the-largest"],
)
def test_a_segment_range_out_of_bounds_is_refused(first, count, text):
    with pytest.raises(ValueError) as info:
        oxedi.SegmentRange(first, count)
    assert str(info.value) == f"SegmentRange: {text}"


def test_a_range_for_a_table_with_no_row_per_segment_is_refused():
    with pytest.raises(ValueError) as info:
        oxedi.read_table(SAMPLE, "claims", segment_range=oxedi.SegmentRange(24, 1))
    assert str(info.value) == (
        'a range of segments was given for table "claims", which has no row per segment; '
        'give a range only for table "segments" or "elements"'
    )


def test_a_range_of_another_parameter_is_refused():
    with pytest.raises(TypeError) as info:
        oxedi.read_table(SAMPLE, "segments", segment_range=(24, 1))
    assert str(info.value) == "must be a SegmentRange or SegmentRangeAuto.EVERY_SEGMENT, not tuple"


@pytest.mark.parametrize(
    ("name", "what", "where"),
    [
        ("diagnostics", "the diagnostics of a read", "oxedi.parse(data).diagnostics"),
        ("*", "every table at once", "oxedi.parse(data).tables"),
    ],
)
def test_a_name_only_a_whole_read_gives_points_to_parse(name, what, where):
    with pytest.raises(ValueError) as info:
        oxedi.read_table(SAMPLE, name)
    assert str(info.value) == (
        f'table "{name}" is not read alone: the name stands for {what}, which a read of the whole '
        f"file gives; read the whole file; in Python, {where}"
    )


def test_parties_is_read_by_name():
    data = path_837p("two_subscribers.837").read_bytes()
    table = alone("parties", data)
    assert table.column_names == [
        "loop", "row", "function", "of_loop", "of_row", "entity_code", "role",
        "name", "first_name", "id_qualifier", "id_kind", "id",
    ]
    assert b"billing_provider" in table.column("role").to_pylist()
    assert "parties" not in oxedi.parse(data).tables


def test_party_ids_is_read_by_name():
    data = path_837p("two_subscribers.837").read_bytes()
    table = alone("party_ids", data)
    assert table.column_names == ["loop", "row", "function", "id_qualifier", "id_kind", "id"]
    assert b"npi" in table.column("id_kind").to_pylist()
    assert "party_ids" not in oxedi.parse(data).tables


def test_party_ids_lists_an_ids_segment():
    data = path_837p("two_subscribers.837").read_bytes()
    rows = alone("party_ids", data).to_pylist()
    billing = [row["id_kind"] for row in rows if row["function"] == b"billing_provider_name"]
    assert billing == [b"npi", b"tax_id"]


def test_a_name_that_is_no_table_is_a_key_error():
    with pytest.raises(KeyError) as info:
        oxedi.read_table(SAMPLE, "claimz")
    assert info.value.args[0].startswith('table "claimz" is not a table of the spec; its tables are "adjustments", "claims", ')


def test_input_that_cannot_be_indexed_is_a_parse_error_with_the_text_of_parse():
    with pytest.raises(oxedi.ParseError) as parsed:
        oxedi.parse(b"not an interchange")
    with pytest.raises(oxedi.ParseError) as info:
        oxedi.read_table(b"not an interchange", "file")
    assert str(info.value) == str(parsed.value)
