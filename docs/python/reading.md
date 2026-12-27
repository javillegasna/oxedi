# Reading 835 files

Read a file into tables, open them in your data library, and get the file back byte for byte.
For files too big to read at once, see [Large files](large-files.md){ #large-files }. For the problems a parse
reports, see [Diagnostics](diagnostics.md){ #diagnostics }.

## Parse a file

```python
import oxedi

result = oxedi.parse_file("remittance.835")   # or oxedi.parse(data) from bytes

import polars as pl

claims = result.tables["claims"].to_polars()
payments = result.tables["payments"].to_polars().with_columns(pl.col(pl.Binary).cast(pl.String))

print(claims.height, payments["total_payment_amount"].sum())  # a sum is a Decimal
print(payments["payer_name"][0], payments["payee_name"][0])
```

```text
4 690.00
ACME HEALTH PLAN SUNRISE CLINIC
```

A count is the height of a table, and a sum is the `sum()` of a column. The payer and the payee are the
`payer_*` and `payee_*` columns of `payments`: `name`, `id`, `address`, `city`, `state` and `zip`.

!!! note "Files with more than one payment"
    `payments` has one row per payment, each with its own payer and payee columns. A file with no
    payer or payee loop holds nulls in them.

!!! warning "A file that is not an 835"
    A file that cannot be read as X12 raises `oxedi.ParseError`, for example one that does not
    start with an `ISA` segment. So does a file of another transaction set than the spec reads,
    as described below. Any other file parses, and its problems come back as
    [diagnostics](diagnostics.md).

`parse`, `parse_file` and `stream` read the version the file declares and use the matching
built-in spec. To choose another one or extend it, see [the spec](../customize/spec.md).

A file whose first `GS08` is `005010X222A1` reads with the built-in 837 professional claim: its
own loops and diagnostics. Its tables are the [automatic tables](#read-every-element-automatic-tables),
which a reading fills when asked (`result.tables` holds `edges` only by default): `2300` holds the
claims, `2400` the service lines and `parties` who each claim is for. To join them with the
payments of an 835, see [Match claims with their payments](../recipes/claims-and-payments.md). Its hierarchical (`HL`) ids
and parent pointers are checked against the nesting of the file: ids count up from 1 in each
transaction, and a pointer names the level the order of the file nests the level under. A file of another
transaction set than the spec reads is refused with `oxedi.ParseError` when its first `GS08`
declares no version the spec covers and its `ST01` holds a code outside the spec's; a wrong `ST01`
under the spec's own `GS08` is a diagnostic. `stream` refuses the same file, before its first
batch; `parse_document` does not make that check.

A file of [another built-in guide](../customize/packages.md#guides-with-automatic-tables-only), such as a 999, is read the same
way: its `GS08` chooses the spec and its tables are the automatic ones.

To share a file's tables without the patient's name, ids and dates, pass `mask=` to any of them.
See [Sharing data without patient information](without-patient-data.md).

## Use the tables

Every parse gives the same five tables, and the `edges` table after them:

| Table | One row per | Linked by |
|---|---|---|
| `payments` | payment (transaction) | none |
| `claims` | claim | `payment` |
| `services` | service line | `payment`, `claim` |
| `adjustments` | claim or service adjustment | `payment`, `claim`, `service` |
| `provider_adjustments` | provider-level adjustment | `payment` |
| `edges` | loop instance that sits in another | see [Follow the edges](#follow-the-edges) |

- `result.tables.keys()` lists the tables. `table.columns` lists a table's columns.
- Under a mask that lists columns to show, `result.shown`, `result.tables.shown` and
  `table.shown` name the columns shown on purpose (see
  [Choose what a mask shows and hides](without-patient-data.md#choose-what-a-mask-shows-and-hides)).
- Amounts are exact decimals and dates are dates.
- Text is kept as the raw bytes of the file (Arrow `binary`), so nothing is lost to an encoding
  guess.

[Tables and columns](../reference/tables.md) describes every column and where it comes from.

### Open a table in your library

=== "Polars"

    ```python
    claims = result.tables["claims"].to_polars()
    print(claims.select("row", "claim_id", "charge_amount", "payment_amount").head(3))
    ```

    ```text
    ┌─────┬────────────┬───────────────┬────────────────┐
    │ row ┆ claim_id   ┆ charge_amount ┆ payment_amount │
    │ --- ┆ ---        ┆ ---           ┆ ---            │
    │ i64 ┆ binary     ┆ decimal[38,2] ┆ decimal[38,2]  │
    ╞═════╪════════════╪═══════════════╪════════════════╡
    │ 1   ┆ b"CLM1001" ┆ 300.00        ┆ 200.00         │
    │ 2   ┆ b"CLM1002" ┆ 700.00        ┆ 400.00         │
    │ 3   ┆ b"CLM2001" ┆ 150.00        ┆ 120.00         │
    └─────┴────────────┴───────────────┴────────────────┘
    ```

=== "pandas"

    ```python
    claims = result.tables["claims"].to_pandas()
    print(claims[["row", "claim_id", "charge_amount", "payment_amount"]].head(3))
    ```

    ```text
       row    claim_id charge_amount payment_amount
    0    1  b'CLM1001'        300.00         200.00
    1    2  b'CLM1002'        700.00         400.00
    2    3  b'CLM2001'        150.00         120.00
    ```

=== "DuckDB"

    ```python
    import duckdb

    claims = result.tables["claims"]
    print(duckdb.sql("select claim_status, sum(payment_amount) from claims group by 1 order by 1"))
    ```

    ```text
    ┌──────────────┬─────────────────────┐
    │ claim_status │ sum(payment_amount) │
    │     blob     │    decimal(38,2)    │
    ├──────────────┼─────────────────────┤
    │ 1            │              320.00 │
    │ 2            │              400.00 │
    │ 4            │                0.00 │
    └──────────────┴─────────────────────┘
    ```

`to_polars()` needs `oxedi[polars]` and `to_pandas()` needs `oxedi[pandas]`.

??? note "Details: any Arrow library reads the tables"
    Tables follow the Arrow PyCapsule interface. Any Arrow-aware library reads them directly,
    without copying the data:

    ```python
    import polars as pl

    pl.DataFrame(result.tables["services"])
    ```

### Join a child table to its parent

`row` numbers the rows of a table from 1, counted from the start of the file. In a table of
loops (`payments`, `claims`, `services`) it is the ordinal of the row's loop instance. In a table
of segments (`adjustments`, `provider_adjustments`) it counts the table's rows, and `edges`
lists no row of those tables. `payment`, `claim` and `service` hold the `row` of the parent. So a
service joins to its claim on `services.claim = claims.row`:

```python
import polars as pl

claims = result.tables["claims"].to_polars()
services = result.tables["services"].to_polars()
lines = services.join(claims.select("row", "claim_id"), left_on="claim", right_on="row")
print(lines.select(pl.col("claim_id", "procedure_code").cast(pl.String), "payment_amount"))
```

```text
┌──────────┬────────────────┬────────────────┐
│ claim_id ┆ procedure_code ┆ payment_amount │
│ ---      ┆ ---            ┆ ---            │
│ str      ┆ str            ┆ decimal[38,2]  │
╞══════════╪════════════════╪════════════════╡
│ CLM1001  ┆ 99213          ┆ 150.00         │
│ CLM1001  ┆ 85025          ┆ 50.00          │
│ CLM1002  ┆ 97110          ┆ 450.00         │
│ CLM2001  ┆ 99212          ┆ 150.00         │
└──────────┴────────────────┴────────────────┘
```

### Follow the edges

The `edges` table lists every loop instance with the instance it sits in. It has one row per
instance that has a parent, and it is always the last table.

| Column | Holds |
|---|---|
| `child_loop`, `child_ordinal` | the loop's name and the instance's ordinal (from 1, per loop name) |
| `parent_loop`, `parent_ordinal` | the same for the instance it sits in |
| `kind` | how it sits there: `nesting` |

An ordinal is the `row` of that instance in its table, so an edge and a reference column say the
same thing. Edges also cover loops no table holds, such as `2000`, the header of a group of
claims. This reads the services of each claim from the edges:

```python
edges = result.tables["edges"].to_polars()
edges = edges.with_columns(pl.col("child_loop", "parent_loop").cast(pl.String))
service_edges = edges.filter(pl.col("child_loop") == "2110", pl.col("parent_loop") == "2100")
print(service_edges.select("child_ordinal", "parent_ordinal"))
```

```text
┌───────────────┬────────────────┐
│ child_ordinal ┆ parent_ordinal │
│ ---           ┆ ---            │
│ i64           ┆ i64            │
╞═══════════════╪════════════════╡
│ 1             ┆ 1              │
│ 2             ┆ 1              │
│ 3             ┆ 2              │
│ 4             ┆ 3              │
└───────────────┴────────────────┘
```

Join the edges to `claims` and you get the same link as the `claim` column:

```python
linked = service_edges.join(
    claims.select("row", "claim_id"), left_on="parent_ordinal", right_on="row"
)
print(linked.select("child_ordinal", pl.col("claim_id").cast(pl.String)))
```

```text
┌───────────────┬──────────┐
│ child_ordinal ┆ claim_id │
│ ---           ┆ ---      │
│ i64           ┆ str      │
╞═══════════════╪══════════╡
│ 1             ┆ CLM1001  │
│ 2             ┆ CLM1001  │
│ 3             ┆ CLM1002  │
│ 4             ┆ CLM2001  │
└───────────────┴──────────┘
```

Service 1 and service 2 sit in claim 1, service 3 in claim 2 and service 4 in claim 3. Loop
names are text, so in Polars they are binary like every text column: cast them to compare. The
mask hides no ordinal and no edge.

## Read one table alone

`oxedi.read_table` reads one table and builds no other. It gives the names, columns and rows of
`read_x12(table_name := ...)` in [DuckDB](../duckdb/reading.md):

```python
from pathlib import Path

data = Path("remittance.835").read_bytes()
claims = oxedi.read_table(data, "claims")
file = oxedi.read_table(data, "file").to_polars().with_columns(pl.col(pl.Binary).cast(pl.String))
print(len(claims), file.select("spec_version", "transaction_set", "segments").row(0))
```

```text
4 ('5010', '835', 62)
```

Besides the spec's tables, automatic ones included, three tables describe the file itself, from a
file of any transaction set:

| Table | One row per |
|---|---|
| `file` | file: spec version, transaction set, segments, bytes, delimiters and guide |
| `segments` | piece of the file: index, id, byte range, bytes and loop |
| `elements` | element, repetition and component of each segment's text, with its range, value and name |

`segment_range` builds the `segments` and `elements` rows of chosen segments only. `first` is the
0-based index of the first segment:

```python
line = oxedi.read_table(data, "segments", segment_range=oxedi.SegmentRange(first=24, count=1))
print(line.to_polars().select("segment", pl.col("id").cast(pl.String)).row(0))
```

```text
(24, 'SVC')
```

A table of the spec refuses a file of another transaction set with `oxedi.ParseError`, as `parse`
does. `diagnostics` and `*` are tables in SQL only: in Python they are `result.diagnostics` and
`result.tables`.

## Elements that repeat

X12 lets some elements repeat inside one segment, as `CTX01` of a 999 does. A column that reads
one is a list, with one item per repetition; the items of a composite are records, one field per
component:

```python
import pyarrow as pa

result = oxedi.parse_file("contexts.999", tables=oxedi.TableSet.ALL)
errors = pa.table(result.tables["2100"])
print(errors.schema.field("business_unit_identifier_ctx01").type)
print(errors["business_unit_identifier_ctx01"][0].as_py())
```

```text
list<item: struct<ctx01_01: binary, ctx01_02: binary>>
[{'ctx01_01': b'CLM01', 'ctx01_02': b'TESTCLAIM01'}, {'ctx01_01': b'SVC02', 'ctx01_02': b'TESTLINE02'}]
```

An element that is absent or empty is null, never an empty list. Of the built-in specs, only the
999s have such columns, one for each `CTX01`; in a spec of your own,
[`max_repetitions`](../customize/spec.md#segmentsidelementsposition) says which elements repeat.

## Read every element: automatic tables

The five tables above are the ones the spec declares. Every spec also has an automatic table for
each loop that repeats and for each segment that repeats inside a loop, with every element of the
file in a column. A reading fills them when you ask for the whole set:

```python
claims_837 = oxedi.parse_file("claims.837", tables=oxedi.TableSet.ALL)
print(claims_837.tables.keys()[:4], len(claims_837.tables.keys()))
```

```text
['edges', '1000A_submitter_edi_contact_information', '2000A', '2000B'] 54
```

The default is `tables=oxedi.TableSet.DECLARED`. `parse`, `parse_file` and `stream` take the
argument, and so do `Spec.tables` and `Spec.schema`, which list the tables without a file. The
837P has no declared table but `edges`, so this is how to read its data today. Asking the spec for
every table is also what derives the automatic ones, the first time, and keeps them in the spec.
A custom spec that cannot derive them raises `oxedi.SpecError` with the name to change. A table
a reading did not fill is a `KeyError` that says to parse with `TableSet.ALL`. The 835 and the 837P
add `parties` and `party_ids` after them: one row per party, and one per id of a party (see [the `parties` table](../reference/tables.md#the-parties-table) and
[the `party_ids` table](../reference/tables.md#the-party_ids-table)); read one alone with
`oxedi.read_table(data, "parties")`.

To see the 837P's tables without a file, or to patch its spec, ask for the built-in by its
transaction set (and [its guide](../customize/spec.md#choose-a-version), `guide="X222A1"`, to name one):

```python
spec_837 = oxedi.Spec.builtin(transaction=oxedi.TransactionSet.T837)
print(len(spec_837.schema(oxedi.TableSet.ALL)))
```

```text
54
```

Which loops get a table, and how the tables and columns are named, are in
[Automatic tables](../reference/tables.md#automatic-tables). The short form:

- A loop table is named after its loop: `2300` holds one row per claim, `2400` one per service
  line.
- A loop that appears at most once is flattened into the columns of the table above it.
- A column is named after its segment's place and its element: `claim_information_clm01` is
  element 1 of `CLM`.
- A table that repeats inside a loop has a table of its own, named after the loop and the
  segment's place, such as `2300_ambulance_certification`.

Every table has a column for each table above it, named after that table. A service line holds
the `row` of its claim in `2300`, of its subscriber in `2000B` and of its patient in `2000C`. The
column is empty when that level is not in the file: a claim directly under its subscriber has no
patient, so its `2000C` is null.

```python
claims = claims_837.tables["2300"].to_polars()
lines = claims_837.tables["2400"].to_polars()
joined = lines.join(
    claims.select("row", pl.col("claim_information_clm01").cast(pl.String)),
    left_on="2300",
    right_on="row",
)
print(joined.select("row", "2300", "2000C", "claim_information_clm01").head(3))
```

```text
shape: (3, 4)
┌─────┬──────┬───────┬─────────────────────────┐
│ row ┆ 2300 ┆ 2000C ┆ claim_information_clm01 │
│ --- ┆ ---  ┆ ---   ┆ ---                     │
│ i64 ┆ i64  ┆ i64   ┆ str                     │
╞═════╪══════╪═══════╪═════════════════════════╡
│ 1   ┆ 1    ┆ null  ┆ CLAIM0904A              │
│ 2   ┆ 1    ┆ null  ┆ CLAIM0904A              │
│ 3   ┆ 2    ┆ null  ┆ CLAIM0904B              │
└─────┴──────┴───────┴─────────────────────────┘
```

The same link is in `edges`. Join its rows of `child_loop == "2400"` and
`parent_loop == "2300"` to `2300` on `parent_ordinal`, and you get the same claim for each line.
[Writing](writing.md) takes the declared tables or the automatic ones, each with `edges`;
`oxedi.write` refuses a mix of the two and says so.

## Get the file back byte for byte

Nothing is dropped: every byte of the file belongs to exactly one segment. The document keeps
them, so it returns the file exactly as it was read:

```python
from pathlib import Path

data = Path("remittance.835").read_bytes()
assert oxedi.parse(data).document.write() == data
```

`document.write()` reproduces the file. To produce a new file from tables, see
[Writing](writing.md).

??? note "Details: a file that starts with a byte order mark"
    A file that starts with a UTF-8 byte order mark is still read. The mark stays in the first
    segment, `write()` gives the file back unchanged, and a `ByteOrderMark` diagnostic says it
    was there.
