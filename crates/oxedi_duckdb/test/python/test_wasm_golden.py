"""The native rows the DuckDB-WASM browser test compares with: test/wasm/golden.json.

Each fixture and sample of crates/oxedi_core/tests/common/mod.rs is read, every table oxedi_schema
lists and *, with the queries of test/wasm/queries.json the browser test runs: per table the row count
and the md5 of its rows (scalar casts only, so every DuckDB version gives the same text); then a
masked read, a COPY ... (FORMAT edi835) and a range of segments whose numbers a prepared statement
binds. OXEDI_ROWS_DIR writes each table's rows there, to diff
with the browser test's. Regenerate with ``UPDATE_GOLDEN=1 make duckdb-oracle``, then read the diff.
"""

from __future__ import annotations

import json
import os
import pathlib
import re
import tempfile

import duckdb

from test_oracle import CORE_TESTS, CRATE, con  # noqa: F401  (con is a fixture)

WASM = CRATE / "test" / "wasm"
GOLDEN = WASM / "golden.json"
QUERIES = json.loads((WASM / "queries.json").read_text())
ROWS_DIR = os.environ.get("OXEDI_ROWS_DIR", "")


def listed(name: str) -> list[str]:
    """The file names of one list constant of the core's test helpers."""
    source = (CORE_TESTS / "common" / "mod.rs").read_text()
    body = re.search(rf"pub const {name}: &\[&str\] = &\[(.*?)\];", source, re.DOTALL)
    assert body is not None, f"no {name} list in tests/common/mod.rs"
    return re.findall(r'"([^"]+)"', body.group(1))


FILES = [f"fixtures/{name}" for name in listed("FIXTURES")] + [
    f"samples/{name}" for name in listed("SAMPLES")
]


def fill(template: str, **values: str) -> str:
    for name, value in values.items():
        template = template.replace(f"${name}", value)
    return template


def tables(con: duckdb.DuckDBPyConnection) -> list[str]:
    return [name for (name,) in con.execute(QUERIES["tables"]).fetchall()]


def first_row(con: duckdb.DuckDBPyConnection, sql: str) -> list[object]:
    row = con.execute(sql).fetchone()
    assert row is not None, sql
    return list(row)


def read(con: duckdb.DuckDBPyConnection, file: str, mask: str) -> dict[str, list[object]]:
    path = str(CORE_TESTS / file)
    read = {}
    for table in tables(con):
        values = {"lines": QUERIES["lines"], "file": path, "table": table, "mask": mask}
        read[table] = first_row(con, fill(QUERIES["rows"], **values))
        if ROWS_DIR:
            folder = pathlib.Path(ROWS_DIR) / ("masked" if mask else "") / file
            folder.mkdir(parents=True, exist_ok=True)
            lines = con.execute(fill(QUERIES["lines"], **values)).fetchall()
            (folder / f"{table}.txt").write_text("".join(f"{line}\n" for _, line in lines))
    return read


def copy(con: duckdb.DuckDBPyConnection, file: str) -> list[object]:
    path = str(CORE_TESTS / file)
    parts = ", ".join(
        fill(QUERIES["copy_table"], file=path, table=table)
        for table in tables(con)
        if table not in QUERIES["copy_skips"]
    )
    with tempfile.TemporaryDirectory() as folder:
        target = str(pathlib.Path(folder) / "copy.835")
        con.execute(fill(QUERIES["copy"], tables=parts, target=target))
        return first_row(con, fill(QUERIES["copied"], target=target))


def ranged(con: duckdb.DuckDBPyConnection) -> dict[str, list[object]]:
    """The rows of a range of segments, the file, the table and the range bound as values."""
    path = str(CORE_TESTS / QUERIES["range_file"])
    read = {}
    for table in QUERIES["range_tables"]:
        row = con.execute(QUERIES["ranged"], [path, table, *QUERIES["range"]]).fetchone()
        assert row is not None, table
        read[table] = list(row)
    return read


def test_the_native_rows_are_the_golden(con: duckdb.DuckDBPyConnection) -> None:  # noqa: F811
    native = {
        "files": {file: read(con, file, "") for file in FILES},
        "masked_file": QUERIES["masked_file"],
        "masked": read(con, QUERIES["masked_file"], QUERIES["mask"]),
        "copy_file": QUERIES["copy_file"],
        "copy": copy(con, QUERIES["copy_file"]),
        "ranged": ranged(con),
    }
    if os.environ.get("UPDATE_GOLDEN") == "1":
        GOLDEN.write_text(json.dumps(native, indent=1) + "\n")
    golden = json.loads(GOLDEN.read_text())
    assert golden == native, "the native rows changed: run UPDATE_GOLDEN=1 make duckdb-oracle"
