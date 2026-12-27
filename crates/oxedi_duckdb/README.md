# oxedi, the DuckDB extension

`oxedi` reads X12 EDI 835 remittance and 837P claim files as DuckDB tables, and writes tables back
into an 835, with the same parser and writer as the [oxedi](../../README.md) Python package and the tables
its spec declares ([Tables and columns](../../docs/reference/tables.md) lists the ones only one of
the two has).
Every DuckDB client (Python, R, Java, Node, Go, .NET, Rust, the CLI) gets it. It loads on
DuckDB 1.5.6 and later.

## Install

```sql
INSTALL oxedi FROM community;
LOAD oxedi;
```

## Use

```sql
FROM read_x12('remittance.835');                                   -- claims (the default table)
FROM read_x12('remits/*.835', table_name := 'services', filename := true);
FROM read_x12('claims.837', transaction := '837');                 -- an 837P: its claims (table 2300)

-- each loop instance with its parent: child_loop, child_ordinal, parent_loop, parent_ordinal, kind
FROM read_x12('remittance.835', table_name := 'edges');

-- the findings of the parse, one row each
FROM read_x12('remits/*.835', table_name := 'diagnostics', ignore_errors := true);

-- every table at once: one row per file, one STRUCT column `tables` of lists of rows
SELECT len(tables.claims) FROM read_x12('remits/*.835', table_name := '*');
```

Write tables back into an 835 with `COPY`. `payments`, `claims` and the rest are tables or
views of those names (`row` numbers the rows from 1; a reference column holds its parent's `row`):

```sql
COPY (
  SELECT {
    'payments':             (SELECT list(t ORDER BY t."row") FROM payments t),
    'claims':               (SELECT list(t ORDER BY t."row") FROM claims t),
    'services':             (SELECT list(t ORDER BY t."row") FROM services t),
    'adjustments':          (SELECT list(t ORDER BY t."row") FROM adjustments t),
    'provider_adjustments': (SELECT list(t ORDER BY t."row") FROM provider_adjustments t)
  }
) TO 'out.835' (FORMAT x12, sender_id 'ACMEPAYER', receiver_id 'SUNRISECLINIC',
                date DATE '2024-01-10', time TIME '09:00');
```

The `tables` column of `table_name := '*'` is that STRUCT already:

```sql
COPY (SELECT tables FROM read_x12('remittance.835', table_name := '*'))
TO 'every.835' (FORMAT x12, sender_id 'ACMEPAYER', receiver_id 'SUNRISECLINIC',
                date DATE '2024-01-10', time TIME '09:00');
```

`read_835` and `FORMAT edi835` are the same function and format under their earlier names, and
stay.

The tables, columns and types `read_x12` returns, without a file (references name their table):

```sql
FROM oxedi_schema();                               -- version := '5010' by default
FROM oxedi_schema(version := '4010') WHERE table_name = 'claims';
FROM oxedi_schema(guide := 'X091A1');              -- the built-in of one guide, here also the 4010
```

Parameters, options, types, limits and writing from your own tables are in the
[DuckDB guide](../../docs/duckdb/index.md).

## Versions

The extension is versioned separately from the Python package (its version is in this crate's
`Cargo.toml`), and its releases are tagged `duckdb-v*`. See [`CHANGELOG.md`](CHANGELOG.md).

## Build and test

From the repository root (Rust, Python 3 and the `extension-ci-tools` submodule are needed):

```bash
git submodule update --init
make configure_ci          # test venv, platform and version (the crate's, as v<version>)
make release               # build/release/extension/oxedi/oxedi.duckdb_extension
make test_release          # SQLLogicTest files in crates/oxedi_duckdb/test/sql
make duckdb-oracle         # read_x12 against oxedi.parse_file, row by row
```

Load a local build with `duckdb -unsigned` and
`LOAD 'build/release/extension/oxedi/oxedi.duckdb_extension';`. `description.yml` is the
descriptor for the community repository.
