"""``oxedi.Mask``: patient data hidden in the tables and diagnostics."""

import ast
import importlib.util
import inspect
import re
from pathlib import Path

import pyarrow
import pytest

import oxedi
from conftest import (
    ALL_FILES,
    GOLDEN,
    SUMMARY_ONLY,
    delimiters_for,
    path_837p,
    read,
)
from test_write import ROUND_TRIP, own_diagnostics, pyx12_findings, write_kept

STUB = Path(oxedi.__file__).parent / "_core.pyi"
KEY = b"oxedi-test-key-0"
MASKED = GOLDEN / "masked"

requires_pyx12 = pytest.mark.skipif(
    importlib.util.find_spec("pyx12") is None, reason="pyx12 is not installed"
)


def rows(table):
    return pyarrow.table(table).to_pylist()


def as_text(value):
    return value.decode() if isinstance(value, bytes) else value


def masked(name, mask=None):
    return oxedi.parse(
        read(name), delimiters=delimiters_for(name), mask=mask or oxedi.Mask(KEY)
    )


def test_masked_tables_render_as_the_golden_files(file_name):
    tables = masked(file_name).tables
    if file_name in SUMMARY_ONLY:
        actual = "".join(f"{name} rows: {len(tables[name])}\n" for name in tables)
        golden = MASKED / f"{file_name}.tables.summary.txt"
    else:
        actual = tables.render()
        golden = MASKED / f"{file_name}.tables.txt"
    assert actual == golden.read_text(encoding="utf-8")


def test_masked_diagnostics_display_as_the_golden_files(file_name):
    diagnostics = masked(file_name).diagnostics
    golden = MASKED / f"{file_name}.diagnostics.txt"
    assert "".join(f"{d}\n" for d in diagnostics) == golden.read_text(
        encoding="utf-8"
    )


def test_each_date_mode_masks_as_before():
    name = "balanced_5010_sample.txt"
    result = masked(name, oxedi.Mask(KEY, dates=oxedi.DateMode.SHIFT))
    assert result.tables.render() == (MASKED / f"{name}.shift.tables.txt").read_text(
        encoding="utf-8"
    )
    assert "".join(f"{d}\n" for d in result.diagnostics) == (
        MASKED / f"{name}.shift.diagnostics.txt"
    ).read_text(encoding="utf-8")
    kept = masked(name, oxedi.Mask(KEY, dates=oxedi.DateMode.KEEP)).tables.render()
    assert kept not in (result.tables.render(), masked(name).tables.render())
    assert repr(oxedi.DateMode.SHIFT) == "DateMode.SHIFT"


def test_a_str_key_is_its_utf8_bytes():
    name = "emedny_sample.txt"
    assert (
        masked(name, oxedi.Mask(KEY.decode())).tables.render()
        == masked(name).tables.render()
    )


def test_stream_batches_concatenate_to_the_masked_parse(file_name):
    mask = oxedi.Mask(KEY)
    whole = masked(file_name, mask)
    batches = list(
        oxedi.stream(read(file_name), delimiters=delimiters_for(file_name), mask=mask)
    )
    for name in whole.tables.keys():
        got = [row for batch in batches for row in rows(batch.tables[name])]
        assert got == rows(whole.tables[name])
    assert [str(d) for b in batches for d in b.diagnostics] == [
        str(d) for d in whole.diagnostics
    ]


def test_parse_file_masks(tmp_path):
    name = "emedny_sample.txt"
    path = tmp_path / name
    path.write_bytes(read(name))
    mask = oxedi.Mask(KEY)
    assert (
        oxedi.parse_file(path, mask=mask).tables.render()
        == masked(name, mask).tables.render()
    )


def test_a_short_key_is_refused_with_the_core_message():
    with pytest.raises(ValueError) as info:
        oxedi.Mask(b"x" * 15)
    assert str(info.value) == "the mask key must be at least 16 bytes long; got 15"


def test_an_empty_key_is_refused_with_the_core_message():
    with pytest.raises(ValueError) as info:
        oxedi.Mask(b"")
    assert str(info.value) == "the mask key must be at least 16 bytes long; got 0"


def test_dates_default_to_year():
    # `inspect.signature` cannot evaluate an object default, so the signature
    # text is read and the behaviour compared.
    assert oxedi.Mask.__text_signature__ == "(key, dates=DateMode.YEAR)"
    name = "emedny_sample.txt"
    year = oxedi.Mask(KEY, dates=oxedi.DateMode.YEAR)
    assert masked(name, oxedi.Mask(KEY)).tables.render() == masked(name, year).tables.render()


def test_a_text_date_mode_is_refused():
    with pytest.raises(TypeError, match="DateMode"):
        oxedi.Mask(b"k" * 16, dates="shift")


def test_adapter_helpers_and_date_mode_have_their_stub_docs():
    stub = ast.parse(STUB.read_text(encoding="utf-8"))
    classes = {n.name: n for n in stub.body if isinstance(n, ast.ClassDef)}

    def stub_node(cls, member=None):
        node = classes[cls]
        if member is None:
            return node
        return next(n for n in node.body if getattr(n, "name", None) == member)

    for runtime, node in [
        (oxedi.Mask.diagnostics, stub_node("Mask", "diagnostics")),
        (oxedi.Mask.with_columns, stub_node("Mask", "with_columns")),
        (oxedi.Diagnostic.external, stub_node("Diagnostic", "external")),
        (oxedi.DateMode, stub_node("DateMode")),
    ]:
        assert inspect.cleandoc(runtime.__doc__) == ast.get_docstring(node)


def test_the_repr_does_not_show_the_key():
    shown = repr(oxedi.Mask(KEY))
    assert KEY.decode() not in shown and "oxedi-test" not in shown


def test_the_repr_shows_the_date_mode():
    assert repr(oxedi.Mask(KEY)) == "Mask(key=<hidden>, dates=DateMode.YEAR)"
    assert repr(oxedi.Mask(KEY, dates=oxedi.DateMode.KEEP)) == (
        "Mask(key=<hidden>, dates=DateMode.KEEP)"
    )


def test_no_masked_patient_value_survives_in_cells_or_diagnostics():
    for name in ["emedny_sample.txt", "balanced_5010_sample.txt"]:
        plain = oxedi.parse(read(name), delimiters=delimiters_for(name))
        result = masked(name)
        ids = {
            as_text(row["patient_id"])
            for row in rows(plain.tables["claims"])
            if row["patient_id"] and len(row["patient_id"]) >= 6
        }
        assert ids
        rendered = result.tables.render() + "".join(
            f"{d}\n" for d in result.diagnostics
        )
        for value in ids:
            assert value not in rendered, (name, value)
        assert all(
            re.fullmatch("[0-9a-f]{16}", as_text(row["patient_id"]))
            for row in rows(result.tables["claims"])
            if row["patient_id"]
        )


def test_a_spec_with_no_tables_masks_every_datum_of_its_diagnostics():
    # A copy of a fixture with a name past its length and a member id where a
    # code belongs: the 837P built-in flags no column, so nothing says where
    # patient data sits and every datum is masked.
    long_name = "TESTPERSON" + "Z" * 60
    data = (
        path_837p("subscriber_claims.837")
        .read_bytes()
        .replace(b"NM1*IL*1*TESTPERSON", b"NM1*IL*1*" + long_name.encode(), 1)
        .replace(b"SBR*P*18*", b"SBR*MBR000001*18*", 1)
    )
    plain = oxedi.parse(data).diagnostics
    assert {d.datum for d in plain} == {long_name.encode(), b"MBR000001"}
    result = oxedi.parse(data, mask=oxedi.Mask(KEY)).diagnostics
    assert len(result) == len(plain)
    for diagnostic in result:
        assert diagnostic.datum not in data, diagnostic
        assert long_name not in str(diagnostic)
        assert "MBR000001" not in str(diagnostic)


@pytest.mark.parametrize("name", ROUND_TRIP)
def test_masked_tables_write_back_with_only_the_files_own_findings(name):
    again = oxedi.parse(write_kept(name, masked(name).tables))
    assert own_diagnostics(name, again.diagnostics)


@requires_pyx12
@pytest.mark.parametrize("name", ROUND_TRIP)
def test_pyx12_finds_nothing_new_in_the_masked_written_file(name):
    original = pyx12_findings(write_kept(name, oxedi.parse(read(name), delimiters=delimiters_for(name)).tables))
    written = pyx12_findings(write_kept(name, masked(name).tables))
    assert not (written - original)


@pytest.mark.parametrize(
    "name", ["masked_findings_5010_sample.txt", "masked_findings_4010_sample.txt"]
)
def test_findings_on_flagged_places_carry_the_cores_masked_datums(name):
    plain = oxedi.parse(read(name), delimiters=delimiters_for(name)).diagnostics
    result = masked(name).diagnostics
    assert len(plain) == len(result) == 5
    # The golden file is the core's own masked rendering of the same key.
    golden = (MASKED / f"{name}.diagnostics.txt").read_text(encoding="utf-8")
    assert "".join(f"{d}\n" for d in result) == golden
    for was, now in zip(plain, result):
        assert as_text(was.datum) not in str(now)
        assert re.fullmatch("[0-9a-f]{16}", as_text(now.datum)), now.datum


def test_a_payment_trace_number_is_a_token_only_under_a_mask():
    name = "balanced_5010_sample.txt"
    plain = rows(oxedi.parse(read(name), delimiters=delimiters_for(name)).tables["payments"])
    hidden = rows(masked(name).tables["payments"])
    for was, now in zip(plain, hidden):
        assert was["trace_number"]
        assert re.fullmatch("[0-9a-f]{16}", as_text(now["trace_number"]))
        assert as_text(now["trace_number"]) != as_text(was["trace_number"])
        assert now["payer_identifier"] == was["payer_identifier"]


SPEC = oxedi.Spec.builtin()
BALANCED = "balanced_5010_sample.txt"


def listing(show=(), hide=()):
    return oxedi.Mask(KEY).with_columns(SPEC, show=show, hide=hide)


@pytest.mark.parametrize(
    ("show", "hide", "text"),
    [
        (["claims"], [], 'mask column "claims" is not written as table.column; write its table, a dot and its column, as "'),
        (["clams.patient_id"], [], 'mask column "clams.patient_id": the spec has no table "clams"; name one of its tables: "adjustments", "claims"'),
        (["claims.patient"], [], 'mask column "claims.patient": table "claims" has no column "patient"; name one of its columns: '),
        ([], ["parties.name"], 'mask column "parties.name": table "parties" cannot be listed, as the codes of each row decide what a mask does with its columns; list a column of a declared or automatic table'),
        (["claims.patient_id"], ["claims.patient_id"], 'mask column "claims.patient_id" is listed both to show and to hide; keep it in one list'),
    ],
)
def test_mask_with_columns_refuses_a_bad_name(show, hide, text):
    with pytest.raises(ValueError) as info:
        listing(show, hide)
    assert str(info.value).startswith(text)


def test_shown_lists_the_columns_unmasked_on_purpose():
    plain = oxedi.parse(read(BALANCED)).tables["claims"]
    hidden = oxedi.parse(read(BALANCED), mask=oxedi.Mask(KEY)).tables["claims"]
    result = oxedi.parse(read(BALANCED), mask=listing(show=["claims.patient_id"]))
    claims = result.tables["claims"]
    assert result.shown == result.tables.shown == claims.shown == ["claims.patient_id"]
    assert result.tables["payments"].shown == []
    for column, kept in [("patient_id", plain), ("patient_last_name", hidden)]:
        assert rows(claims) and [r[column] for r in rows(claims)] == [r[column] for r in rows(kept)]
    assert [r["patient_id"] for r in rows(hidden)] != [r["patient_id"] for r in rows(plain)]


def test_show_of_a_clear_column_is_not_reported():
    result = oxedi.parse(read(BALANCED), mask=listing(show=["payments.payer_name"]))
    assert result.shown == []
    assert oxedi.parse(read(BALANCED), mask=oxedi.Mask(KEY)).shown == []
    assert oxedi.parse(read(BALANCED)).shown == []


def test_read_table_and_stream_report_shown():
    mask = listing(show=["claims.patient_id", "services.service_date"])
    data = read(BALANCED)
    assert oxedi.read_table(data, "claims", mask=mask).shown == ["claims.patient_id"]
    assert oxedi.read_table(data, "segments", mask=mask).shown == []
    stream = oxedi.stream(data, mask=mask)
    assert stream.shown == ["claims.patient_id", "services.service_date"]
    batches = list(stream)
    assert batches and all(b.tables.shown == stream.shown for b in batches)
    assert all(b.tables["services"].shown == ["services.service_date"] for b in batches)


def test_mask_repr_hides_the_key_and_counts_the_lists():
    mask = listing(show=["claims.patient_id"], hide=["claims.charge_amount", "payments.payer_name"])
    assert repr(mask) == "Mask(key=<hidden>, dates=DateMode.YEAR, show=1, hide=2)"
    with pytest.raises(ValueError) as info:
        listing(show=["claims.nope"])
    assert all(KEY.decode() not in text for text in [repr(mask), str(info.value)])
    assert oxedi.Mask.with_columns.__text_signature__ == "($self, spec, show=(), hide=())"


@pytest.mark.parametrize("dates", [oxedi.DateMode.YEAR, oxedi.DateMode.SHIFT])
def test_a_list_applies_only_where_the_column_reads_what_it_read(dates):
    columns = {"patient_id": {"element": 3}, "charge_amount": {"element": 4}}
    patched = SPEC.patch({"tables": {"claims": {"columns": columns}}})
    data = read(BALANCED)
    listed = oxedi.Mask(KEY, dates).with_columns(
        SPEC, show=["claims.patient_id"], hide=["claims.charge_amount"]
    )
    plain = oxedi.parse(data, spec=patched).tables["claims"]
    assert [r["patient_id"] for r in rows(plain)][0] == b"DOE"
    base = oxedi.parse(data, spec=patched, mask=oxedi.Mask(KEY, dates))
    result = oxedi.parse(data, spec=patched, mask=listed)
    assert result.shown == []
    assert rows(result.tables["claims"]) == rows(base.tables["claims"])
