"""read_835 with mask_key against oxedi.parse_file with oxedi.Mask.

For every parsable input, every table and `diagnostics` must hold the same
rows as the masked parse, for each date mode.
"""

from __future__ import annotations

import pathlib
import re

import duckdb
import oxedi
import pytest

from test_oracle import (
    DIAGNOSTICS,
    PARSABLE,
    assert_same,
    con,  # noqa: F401  (fixture)
    fetched,
    file_id,
    oracle_diagnostics,
    oracle_table,
    read_835,
    read_alone,
    tables_of,
)

KEY = "oxedi-test-key-0"
# The SQL word of each date mode, and the mode the Python mask takes.
MODES = {
    "year": oxedi.DateMode.YEAR,
    "shift": oxedi.DateMode.SHIFT,
    "keep": oxedi.DateMode.KEEP,
}


def masked_read(con: duckdb.DuckDBPyConnection, path: pathlib.Path, table: str, mode: str):
    relation = con.execute(
        "SELECT * FROM read_835(?, table_name := ?, binary := true, mask_key := ?, mask_dates := ?)",
        [str(path), table, KEY, mode],
    )
    return fetched(relation)


@pytest.mark.parametrize("mode", MODES)
@pytest.mark.parametrize("path", PARSABLE, ids=file_id)
def test_every_masked_table_equals_the_masked_parse(con, path, mode) -> None:  # noqa: F811
    result = oxedi.parse_file(str(path), mask=oxedi.Mask(KEY, dates=MODES[mode]))
    for table in tables_of(result):
        if table == DIAGNOSTICS:
            expected = oracle_diagnostics(result)
        else:
            expected = oracle_table(result, table)
        assert_same(f"{file_id(path)} {table} {mode}", masked_read(con, path, table, mode), expected)


@pytest.mark.parametrize("mode", MODES)
@pytest.mark.parametrize("path", PARSABLE, ids=file_id)
def test_the_masked_structure_read_alone_equals_read_835(con, path, mode) -> None:  # noqa: F811
    mask = oxedi.Mask(KEY, dates=MODES[mode])
    for table in ("segments", "elements"):
        expected = read_alone(path, table, mask=mask)
        assert_same(f"{file_id(path)} {table} {mode}", masked_read(con, path, table, mode), expected)


def test_a_masked_diagnostic_does_not_quote_the_patient(con, tmp_path) -> None:  # noqa: F811
    # An over-long member id in the patient segment is a finding whose datum
    # would quote it.
    source = pathlib.Path(__file__).resolve().parents[3] / "oxedi_core/tests/fixtures/balanced_5010_sample.txt"
    data = source.read_bytes()
    original = re.search(rb"NM1\*QC\*1\*[^*]*\*[^*]*\*[^*]*\*[^*]*\*[^*]*\*MI\*([^*~]+)", data)
    assert original, "the fixture has a patient NM1"
    member = original.group(1)
    long = member + b"X" * 100
    path = tmp_path / "long.835"
    path.write_bytes(data.replace(member, long, 1))
    plain = con.execute(
        "SELECT datum FROM read_835(?, table_name := 'diagnostics')", [str(path)]
    ).fetchall()
    assert any(long.decode() in (row[0] or "") for row in plain), "the finding quotes the id"
    rows = con.execute(
        "SELECT datum FROM read_835(?, table_name := 'diagnostics', mask_key := ?)",
        [str(path), KEY],
    ).fetchall()
    assert rows
    assert not any(member.decode() in (row[0] or "") for row in rows)


def test_a_parameter_a_variable_and_a_macro_give_the_literal_keys_cells(con) -> None:  # noqa: F811
    path = pathlib.Path(__file__).resolve().parents[3] / "oxedi_core/tests/fixtures/balanced_5010_sample.txt"
    quoted = str(path).replace("'", "''")
    literal = con.execute(
        f"SELECT * FROM read_835('{quoted}', binary := true, mask_key := '{KEY}', mask_dates := 'shift')"
    ).fetchall()
    assert literal
    parameter = con.execute(
        "SELECT * FROM read_835(?, binary := true, mask_key := ?, mask_dates := ?)",
        [str(path), KEY, "shift"],
    ).fetchall()
    assert parameter == literal
    con.execute("SET VARIABLE test_mask_key = ?", [KEY])
    variable = con.execute(
        f"SELECT * FROM read_835('{quoted}', binary := true, "
        "mask_key := getvariable('test_mask_key'), mask_dates := 'shift')"
    ).fetchall()
    assert variable == literal
    con.execute(
        "CREATE OR REPLACE MACRO masked_claims(p) AS TABLE "
        "SELECT * FROM read_835(p, binary := true, mask_key := getvariable('test_mask_key'), "
        "mask_dates := 'shift')"
    )
    assert con.execute("SELECT * FROM masked_claims(?)", [str(path)]).fetchall() == literal
