"""TEMPORARY (JAV-18): run queries.sql in the Python DuckDB (MSVC host)."""
import pathlib
import sys

import duckdb

extension, queries, out = sys.argv[1:4]
pathlib.Path(out).mkdir(parents=True, exist_ok=True)
con = duckdb.connect(config={"allow_unsigned_extensions": "true"})
print("host:", con.sql("SELECT version(), (SELECT platform FROM pragma_platform())").fetchall())
con.execute(f"LOAD '{extension}'")
print("loaded:", con.sql("SELECT extension_name, loaded, extension_version FROM duckdb_extensions() WHERE extension_name = 'oxedi'").fetchall())
for line in pathlib.Path(queries).read_text(encoding="utf-8").splitlines():
    if line.strip():
        con.execute(line.replace("{OUT}", out))
print("statements ok")
