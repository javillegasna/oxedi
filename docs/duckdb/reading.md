# Reading with SQL

`read_x12` reads 835 files into a table: one file, a folder, a list or a remote bucket, and
[837P files](#read-an-837p) with `transaction := '837'`. This page covers its parameters, how it
handles bad files and how it types text.

`read_835` is the same function under its earlier name. It stays, with the same parameters and
the same result, so a query that calls it needs no change.

## Read one table of many files

`read_x12(path, ...)` takes a path, a glob pattern or a list of them. It returns one table per
call:

```sql
FROM read_x12('remittance.835');                                   -- claims (the default table)
FROM read_x12('remits/*.835', table_name := 'services', filename := true);
FROM read_x12(['a.835', 'b.835'], table_name := 'payments');
```

Add `filename := true` to know which file each row came from:

```sql
SELECT filename, count(*) AS services
FROM read_x12('remits/*.835', table_name := 'services', filename := true)
GROUP BY filename
ORDER BY filename;
```

```text
┌──────────────┬──────────┐
│   filename   │ services │
│   varchar    │  int64   │
├──────────────┼──────────┤
│ remits/a.835 │        4 │
│ remits/b.835 │        4 │
│ remits/c.835 │       10 │
└──────────────┴──────────┘
```

!!! note "Joining tables across files"
    Row numbers restart in every file. Join a child table to its parent on `filename` and the
    row number together. [A Parquet lakehouse](../recipes/lakehouse.md) shows the join.

## Join a child to its parent

`row` numbers the rows of a table from 1, counted from the start of the file. In a table of loops
(`payments`, `claims`, `services`) it is the ordinal of the row's loop instance: the first claim
is `1`, the second `2`. In a table of segments (`adjustments`, `provider_adjustments`) it counts
the table's rows, and `edges` lists no row of those tables. A reference column (`payment`,
`claim`, `service`) holds the `row` of the parent. Join on it:

```sql
SELECT c."row" AS claim, count(*) AS services
FROM read_x12('remittance.835', table_name := 'claims') c
JOIN read_x12('remittance.835', table_name := 'services') s ON s.claim = c."row"
GROUP BY ALL
ORDER BY 1;
```

```text
┌───────┬──────────┐
│ claim │ services │
│ int64 │  int64   │
├───────┼──────────┤
│     1 │        2 │
│     2 │        1 │
│     3 │        1 │
└───────┴──────────┘
```

A claim without a service line does not appear in this inner join.

## Read the edges

`table_name := 'edges'` returns one row for each loop instance that has a parent:

| Column | Type | Meaning |
|---|---|---|
| `child_loop` | `VARCHAR` | the loop of the child, as the spec names it |
| `child_ordinal` | `BIGINT` | the child's ordinal, counted per loop from 1 |
| `parent_loop` | `VARCHAR` | the loop of the parent |
| `parent_ordinal` | `BIGINT` | the parent's ordinal |
| `kind` | `VARCHAR` | `nesting`, the only kind today |

The interchange is the root and has no row. The envelope loops (`group`, `transaction`) and
every other loop of the spec have one. Ordinals and edges are never masked.

```sql
SELECT * FROM read_x12('remittance.835', table_name := 'edges')
WHERE child_loop IN ('2100', '2110')
ORDER BY child_loop, child_ordinal;
```

```text
┌────────────┬───────────────┬─────────────┬────────────────┬─────────┐
│ child_loop │ child_ordinal │ parent_loop │ parent_ordinal │  kind   │
│  varchar   │     int64     │   varchar   │     int64      │ varchar │
├────────────┼───────────────┼─────────────┼────────────────┼─────────┤
│ 2100       │             1 │ 2000        │              1 │ nesting │
│ 2100       │             2 │ 2000        │              1 │ nesting │
│ 2100       │             3 │ 2000        │              2 │ nesting │
│ 2100       │             4 │ 2000        │              2 │ nesting │
│ 2110       │             1 │ 2100        │              1 │ nesting │
│ 2110       │             2 │ 2100        │              1 │ nesting │
│ 2110       │             3 │ 2100        │              2 │ nesting │
│ 2110       │             4 │ 2100        │              3 │ nesting │
└────────────┴───────────────┴─────────────┴────────────────┴─────────┘
```

A loop name is a loop of the spec, not a table: `2100` is a claim and `2110` a service. A claim's
parent loop is `2000`, the header number group, so a claim has no single edge to its payment; the
`payment` column of `claims` gives that link.

`packages` reads with a stack of package files of your own instead of a built-in (see
[the columns without a file](#see-the-columns-without-a-file)):

```sql
SELECT count(*) FROM read_x12('remittance.835', packages := ['packages/oxedi/envelope/005010.json', 'packages/oxedi/dictionary/005010.json', 'packages/oxedi/blocks/005010.json', 'packages/oxedi/transaction-set/005010/835.json', 'packages/oxedi/guide/005010/835/X221A1.json', 'packages/oxedi/views/005010/835/X221A1.json']);
```

To save a table as Parquet, wrap the query in DuckDB's `COPY`:

```sql
COPY (SELECT * FROM read_x12('remits/*.835', table_name := 'claims')) TO 'claims.parquet';
```

## Parameters

| Parameter | Default | Meaning |
|---|---|---|
| `table_name` | `'claims'` (`'2300'` for an 837P, `'transaction'` for a set that declares none) | `payments`, `claims`, `services`, `adjustments`, `provider_adjustments`, `edges`, `diagnostics`, `file`, `segments`, `elements` or `*` (every table at once, [below](#read-every-table-at-once)) |
| `filename` | `false` | add a `filename` column with the path each row came from |
| `version` | the file's own | force the built-in spec, `'5010'` or `'4010'`. By default each file uses the version it declares (5010 if none) |
| `transaction` | `'835'` | the transaction set whose built-in spec gives the tables: `'835'`, `'837'` ([the 837P](#read-an-837p)) or [another built-in set](#read-another-transaction-set). NULL is the default |
| `guide` | the first of the set and version | force the built-in spec of one guide, named as its GS08 code ends: `'X221A1'` (835, 5010), `'X091A1'` (835, 4010) `'X222A1'` (837, 5010) or one of [another set](#read-another-transaction-set). Without `version`, the guide's own version is used. It is looked for in the set `transaction` names; NULL is the default |
| `packages` | none | a stack of package files, bases first and the top last, read instead of a built-in; not with `version`, `transaction` or `guide` |
| `binary` | `false` | return text columns as `BLOB` (the raw bytes) instead of `VARCHAR` |
| `ignore_errors` | `false` | report a file that is not an X12 interchange as a `diagnostics` row and go on. A file of another transaction set still fails the query |
| `mask_key` | none | hide patient data: a key of at least 16 bytes. NULL is refused. See [Sharing data without patient information](../python/without-patient-data.md) |
| `mask_dates` | `'year'` | with `mask_key`, how masked dates change: `'year'`, `'shift'` or `'keep'`. An error without `mask_key` |
| `mask_show` | none | with `mask_key`, a list of columns to read as without a mask, each `'table.column'` ([below](#choose-what-a-mask-shows-and-hides)). An error without `mask_key`; NULL is refused |
| `mask_hide` | none | with `mask_key`, a list of columns to mask whatever the spec says, each `'table.column'`. An error without `mask_key`; NULL is refused |
| `delimiters` | the ISA's | the delimiters to read every file with, the struct [`COPY`](writing.md#options) takes, such as `{'release': '?'}`: a field left out is `*`, `:`, `~`, repetition `^`, no release. NULL is refused. Give it for a file written with a release character, which the ISA cannot declare |
| `segment_range` | every segment | with `table_name := 'segments'` or `'elements'`, build only the rows of these segments: `{'first': 24, 'count': 1}` ([below](#read-chosen-segments)). An error with any other table. NULL is refused |

`read_x12` refuses a file of another transaction set than the one `transaction` names, such as an
837P read without `transaction := '837'` or an 835 read with it, with an error that names
the file, the segment and the codes: its first `GS08` declares no version of the spec it is checked
against and its `ST01` holds a code outside that spec's. Without `version` or `guide`, the spec is the
built-in of that set the file's `GS08` chooses, or the set's first when it chooses none. A
wrong `ST01` under the spec's own `GS08` is a diagnostic. The refusal fails the query, also with
`ignore_errors := true` and for the `diagnostics` table: read a folder that mixes transaction sets
with a glob that matches only the files of one.

!!! note "Forwarding a macro parameter"
    Inside a macro with a literal path, forward the parameter with `=`, as in
    `table_name = tbl`; it works in every DuckDB version. Newer versions also substitute a
    parameter given with `:=` or `=>`; older ones do not, and `read_x12` refuses it when the
    macro is created.

    ```sql
    CREATE MACRO remit_table(tbl) AS TABLE
        SELECT * FROM read_x12('remits/a.835', table_name = tbl);
    SELECT count(*) FROM remit_table('payments');
    ```

To see the columns of a table, describe it on any file:

```sql
DESCRIBE SELECT * FROM read_x12('remittance.835', table_name := 'claims');
```

[Tables and columns](../reference/tables.md) lists them all.

## Read an 837P

`transaction := '837'` reads professional claims (837P, `005010X222A1`). Its spec declares no
table of its own, so the tables are the automatic ones, one per loop or segment that repeats,
named after it: `2300` holds the claims and is the default table, `2400` the service lines, and
`parties` every submitter, provider, subscriber and payer. A column is named after its
segment's place and element, and a table refers to the ones above it by their `row`:

```sql
SELECT c.claim_information_clm01 AS claim, c.claim_information_clm02 AS charge, count(*) AS lines
FROM read_x12('billed.837', transaction := '837') c
JOIN read_x12('billed.837', transaction := '837', table_name := '2400') s ON s."2300" = c."row"
GROUP BY ALL
ORDER BY claim;
```

```text
┌────────────┬───────────────┬───────┐
│   claim    │    charge     │ lines │
│  varchar   │ decimal(38,2) │ int64 │
├────────────┼───────────────┼───────┤
│ CLAIM0901A │        150.00 │     2 │
│ CLAIM0901B │         80.00 │     1 │
└────────────┴───────────────┴───────┘
```

A table's name that starts with a digit is written in double quotes as a column (`s."2300"`).
`oxedi_schema(transaction := '837')` lists the tables and their columns, `version`, `mask_key`
and the other parameters work as for an 835, and `COPY` does not write an 837P.

## Read another transaction set

`transaction` also names the other built-in sets, whose guides are listed in
[Packages](../customize/packages.md#guides-with-automatic-tables-only). Their tables are the automatic ones, and without
`table_name` the table is `transaction`, with one row for each transaction (`ST`). The transactions a 999 rejects:

```sql
SELECT transaction_set_response_header_ak202 AS control, transaction_set_response_trailer_ik501 AS result
FROM read_x12('received.999', transaction := '999', table_name := '2000')
WHERE result <> 'A';
```

```text
┌─────────┬─────────┐
│ control │ result  │
│ varchar │ varchar │
├─────────┼─────────┤
│ 0001    │ R       │
└─────────┴─────────┘
```

## Choose what a mask shows and hides

With `mask_key`, `mask_show` lists the columns to read as without a mask and `mask_hide` the
columns to mask whatever the spec says: text becomes a token, a date follows `mask_dates` and any
other value is NULL. Each name is `'table.column'` of a table of the spec, an automatic table of
an 837P included, and the lists apply to every table of the call, `*` too:

```sql
SELECT patient_last_name, patient_first_name, charge_amount
FROM read_x12('remittance.835', mask_key := 'a-secret-of-at-least-16-bytes',
              mask_show := ['claims.patient_last_name'], mask_hide := ['claims.charge_amount'])
LIMIT 2;
```

```text
┌───────────────────┬────────────────────┬───────────────┐
│ patient_last_name │ patient_first_name │ charge_amount │
│      varchar      │      varchar       │ decimal(38,2) │
├───────────────────┼────────────────────┼───────────────┤
│ DOE               │ c831a0a2f442d2be   │          NULL │
│ ROE               │ 87490393d84749d0   │          NULL │
└───────────────────┴────────────────────┴───────────────┘
```

```sql
SELECT claim_information_clm01, claim_information_clm02
FROM read_x12('claims.837', transaction := '837', mask_key := 'a-secret-of-at-least-16-bytes',
              mask_show := ['2300.claim_information_clm01']);
```

The lists do what `Mask.with_columns` does in Python, with the same rules for what a shown or a
hidden column changes: see
[Choose what a mask shows and hides](../python/without-patient-data.md#choose-what-a-mask-shows-and-hides).
A name is checked when the query is bound, against the built-in of `transaction`, `version` and
`guide` (the set's first without the last two) or the `packages` stack: a name with no dot, a table
or a column that spec lacks, a column of `parties`, `party_ids` or `edges` and a name in both
lists are refused. Without `version` or `guide`, a file that declares another version is read with its own
built-in, and a list applies there by table and column name: a name that built-in lacks changes
nothing, without an error. SQL does not report which listed columns were shown.

## See the columns without a file

`oxedi_schema` lists every table `read_x12` returns, one row per column, without a file:

```sql
FROM oxedi_schema(version := '5010', binary := false);
```

| Column | Type | Meaning |
|---|---|---|
| `table_name` | `VARCHAR` | The table, as `table_name :=` names it. `diagnostics`, `file`, `segments` and `elements` come last. |
| `column_name` | `VARCHAR` | The column. |
| `column_type` | `VARCHAR` | The type `read_x12` gives it, as `DESCRIBE` writes it. |
| `parent` | `VARCHAR` | For a reference column (`payment`, `claim`, `service`), the table whose `row` it holds; `NULL` otherwise. |
| `position` | `INTEGER` | The column's place in its table, from 1. |

`version` picks the built-in spec, `'5010'` or `'4010'`; left out or `NULL`, it is `'5010'`.
`transaction := '837'` describes the tables of the 837P instead of the 835's, and `guide` picks a
built-in as in `read_x12`: `oxedi_schema(guide := 'X091A1')` describes the 4010's.
`binary := true` turns text columns into `BLOB`; `binary` must not be `NULL`. The types are the
ones `DESCRIBE` gives for `read_x12` with the same `version`, `guide` and `binary`.

```sql
SELECT table_name, column_name, parent
FROM oxedi_schema()
WHERE parent IS NOT NULL
ORDER BY table_name, position;
```

```text
┌──────────────────────┬─────────────┬──────────┐
│      table_name      │ column_name │  parent  │
│       varchar        │   varchar   │ varchar  │
├──────────────────────┼─────────────┼──────────┤
│ adjustments          │ payment     │ payments │
│ adjustments          │ claim       │ claims   │
│ adjustments          │ service     │ services │
│ claims               │ payment     │ payments │
│ provider_adjustments │ payment     │ payments │
│ services             │ payment     │ payments │
│ services             │ claim       │ claims   │
└──────────────────────┴─────────────┴──────────┘
```

`diagnostics`, `file`, `segments` and `elements` are listed because `read_x12` returns them; `COPY` does not take them. `segments` and `elements` are described as an unmasked read returns them; a masked read has no `raw` column in `segments` and no `start`, `end` or `value` column in `elements`. `*` is not listed: its one column holds the tables listed here.

`packages` describes the tables of a stack of package files of your own instead of a built-in.
The last file is the top and the others are its bases, in any order; the files are read with
DuckDB's file system and the stack is checked as `oxedi.validate_stack` checks it. It cannot be
given with `version`, `transaction` or `guide`, and it lists the whole stack (the shipped files too).

```sql
SELECT DISTINCT table_name FROM oxedi_schema(packages := ['packages/oxedi/envelope/005010.json', 'packages/oxedi/dictionary/005010.json', 'packages/oxedi/blocks/005010.json', 'packages/oxedi/transaction-set/005010/835.json', 'packages/oxedi/guide/005010/835/X221A1.json', 'packages/oxedi/views/005010/835/X221A1.json']);
```

## Read the file

`table_name := 'file'` returns one row for each file read, about the file itself:

| Column | Type | Meaning |
|---|---|---|
| `spec_version` | `VARCHAR` | the version of the built-in spec the file was read with; NULL for a spec from `packages` |
| `transaction_set` | `VARCHAR` | the transaction set of that spec, such as `835`; NULL for a spec from `packages` |
| `segments` | `BIGINT` | the number of segments in the file; a piece without an identifier, such as a line break alone at the end of the file, is not counted |
| `bytes` | `BIGINT` | the size of the file in bytes |
| `element`, `component`, `segment` | `VARCHAR` | the element delimiter, the component delimiter and the segment terminator |
| `repetition` | `VARCHAR` | the repetition delimiter; NULL when the file has none (a 4010 file) |
| `guide` | `VARCHAR` | the guide of that spec, such as `X221A1`, as the `guide` parameter takes it; NULL for a spec from `packages` |

A file of another transaction set (an 837P) is not refused here: its row names its own set.
The row holds no patient data, so a mask changes nothing in it.

## Read the segments

`table_name := 'segments'` returns one row for each piece of the file, in file order:

| Column | Type | Meaning |
|---|---|---|
| `segment` | `BIGINT` | the 0-based index of the piece, the number `diagnostics` gives a segment |
| `id` | `VARCHAR` | the segment identifier, such as `CLP`; NULL for a piece without one |
| `start`, `end` | `BIGINT` | the byte range of `raw` in the file; `end` is one past the last byte |
| `raw` | `BLOB` | the original bytes of the piece, a `BLOB` whatever `binary` says |
| `loop`, `loop_ordinal` | `VARCHAR`, `BIGINT` | the loop instance that holds the segment, named as [`edges`](../reference/tables.md#edges) names one; NULL for a segment no loop holds |

With `binary := true`, `id` and `loop` are `BLOB` like `raw`; the other columns keep their types.

Every byte of the file is in one row: a piece without an identifier, such as a line break alone
at the end, keeps its row, so `raw` joined in order is the file and `start` and `end` leave no
gap. The `file` table counts only the pieces that have an identifier, so it can be smaller than
this table. The table checks no transaction set: `loop` and `loop_ordinal` come from the spec the
file was read with. With `mask_key` the `raw` column is not in the result; `id` is the piece's
first element, so a malformed piece can still show data there, as `diagnostics` can.

## Read the elements

`table_name := 'elements'` returns one row for each part of each segment's text, in file order, as
oxedi splits it: the segment identifier, then each element, and after a composite element one row
for each of its components. An element that may repeat has these rows once per repetition.

| Column | Type | Meaning |
|---|---|---|
| `segment` | `BIGINT` | the 0-based index of the segment, the `segment` of [`segments`](#read-the-segments) |
| `kind` | `VARCHAR` | `id` (the segment identifier), `simple` (an element with one value), `composite` (an element with components) or `component` (one value of a composite) |
| `element` | `BIGINT` | the element's position, from 1: `2` for `CLP02`; NULL for the `id` row |
| `repetition` | `BIGINT` | the repetition's position in its element, from 1; NULL for an element that may not repeat |
| `component` | `BIGINT` | the component's position in its composite, from 1; NULL for the other kinds |
| `start`, `end` | `BIGINT` | the byte range of the part in the file, from 0, as `segments` counts; `end` is one past the last byte, and the delimiters around the part are outside the range |
| `value` | `VARCHAR` | the part's value; empty for an empty element, NULL for a `composite` row, whose values are in its `component` rows |
| `name` | `VARCHAR` | the name the spec gives the element or the component; NULL when it defines none, and for the `id` row |

```sql
SELECT kind, element, component, start, "end", value, name
FROM read_x12('remittance.835', table_name := 'elements')
WHERE segment = 24;
```

```text
┌───────────┬─────────┬───────────┬───────┬───────┬─────────┬─────────────────────────────────────────────────┐
│   kind    │ element │ component │ start │  end  │  value  │                      name                       │
│  varchar  │  int64  │   int64   │ int64 │ int64 │ varchar │                     varchar                     │
├───────────┼─────────┼───────────┼───────┼───────┼─────────┼─────────────────────────────────────────────────┤
│ id        │    NULL │      NULL │   725 │   728 │ SVC     │ NULL                                            │
│ composite │       1 │      NULL │   729 │   737 │ NULL    │ composite_medical_procedure                     │
│ component │       1 │         1 │   729 │   731 │ HC      │ product_or_service_id_qualifier                 │
│ component │       1 │         2 │   732 │   737 │ 99213   │ procedure_code                                  │
│ simple    │       2 │      NULL │   738 │   741 │ 200     │ line_item_charge_amount                         │
│ simple    │       3 │      NULL │   742 │   745 │ 150     │ line_item_provider_payment_amount               │
│ simple    │       4 │      NULL │   746 │   746 │         │ national_uniform_billing_committee_revenue_code │
│ simple    │       5 │      NULL │   747 │   748 │ 1       │ units_of_service_paid_count                     │
└───────────┴─────────┴───────────┴───────┴───────┴─────────┴─────────────────────────────────────────────────┘
```

A segment without text, such as a line break alone at the end of the file, has no row here. An
element is split on the repetition delimiter only when the spec lets it repeat, and then on the
component delimiter, as every segment is: the last element of the `ISA`, which holds the component delimiter
itself, is a `composite` of two empty components. With a release character (`delimiters`), `start`
and `end` cover the part as written and `value` is the part without its release characters. The
names come from the spec the file was read with, so a place a 4010 file's spec does not define has
no name. Like `segments`, the table checks no transaction set. With `binary := true` the text
columns are `BLOB`.

With `mask_key` the `start`, `end` and `value` columns are not in the result: the rows say which
elements and components each segment has and what they are called, not what they hold or how long
it is.

## Read elements that repeat

A column that reads an element that may repeat is a `LIST` with one item per repetition, and a
`LIST` of `STRUCT` when the element is a composite, as `CTX01` of a 999 is:

```sql
SELECT "row", context.ctx01_01, context.ctx01_02
FROM read_x12('contexts.999', transaction := '999', table_name := '2100'),
     unnest(business_unit_identifier_ctx01) AS u(context);
```

An element that is absent or empty is NULL, never an empty list. `oxedi_schema` gives these types
too, such as `STRUCT(ctx01_01 VARCHAR, ctx01_02 VARCHAR)[]`. Of the built-in specs, the 999s have
one for each `CTX01`, and other guides have theirs, such as the 837P's `DMG05`; in a spec of your own,
[`max_repetitions`](../customize/spec.md#segmentsidelementsposition) says which elements repeat.

## Read chosen segments

`segments` and `elements` have a row or more for every segment of the file. To read a few
segments of a large file, name them with `segment_range`, a struct of the 0-based index of the
`first` segment and the `count` of segments to read:

```sql
SELECT kind, element, component, value, name
FROM read_x12('remittance.835', table_name := 'elements',
              segment_range := {'first': 24, 'count': 1});
```

The rows are the ones `WHERE segment >= first AND segment < first + count` gives, and a `WHERE`
still applies to them, but only those rows are built: `elements` reads the chosen segments alone,
and `segments` reads the file up to the last of them, since the loop of a segment depends on the
segments before it. With several files the range is taken of each file.

Both fields are whole numbers from 0 to 4294967295; anything else, such as a negative number, a
decimal, a missing field or NULL, is an error that shows the value given. A range that goes past
the file's last segment stops there, and one that starts past it, or has a `count` of 0, gives no
rows: files differ in length, and a filter gives none either. In a prepared statement the two
numbers can be parameters, as in `segment_range := {'first': ?, 'count': ?}`. DuckDB-WASM binds a
JavaScript number as a `DOUBLE`, so cast it there: `?::BIGINT`. Any other table refuses
`segment_range`: its rows are not one per segment.

## Read every table at once

`table_name := '*'` returns one row for each file, with one column, `tables`: a `STRUCT` with a
field per table of the spec, `edges` last, each a list of that table's rows as `STRUCT`s. A list
holds the rows its separate table returns, masked the same way with `mask_key`.

```sql
SELECT filename, len(tables.claims), tables.claims[1].claim_id
FROM read_x12('remits/*.835', table_name := '*', filename := true);
```

The column is the shape [`COPY`](writing.md) takes, so a read goes straight back out:

```sql
COPY (SELECT tables FROM read_x12('remittance.835', table_name := '*'))
TO 'every.835' (FORMAT x12, sender_id 'ACMEPAYER', receiver_id 'SUNRISECLINIC',
                date DATE '2024-01-10', time TIME '09:00');
```

With `ignore_errors`, a file that is not an interchange gives no row. In DuckDB-WASM, register the
`COPY` target first, as [writing](writing.md#write-a-file) says.

## Read the diagnostics

`table_name := 'diagnostics'` returns the diagnostics of the parse, one row each:

```sql
SELECT filename, level, kind, datum
FROM read_x12('remits/*.835', table_name := 'diagnostics', filename := true, ignore_errors := true);
```

The example files are clean, so this returns no rows.
[Diagnostics](../python/diagnostics.md) explains each field.

## Skip files that are not interchanges

Without `ignore_errors`, a file that is not an interchange fails the query. With it:

- The file contributes no rows to any table.
- It adds one `diagnostics` row whose `rule` is the error.

So run the query with `table_name := 'diagnostics'` as well, to see what was skipped. In that
row, `datum` holds the bytes found instead of `ISA`:

- By default, as escaped ASCII text: other bytes are written as `\xNN`, so it is always valid
  UTF-8.
- With `binary := true`, raw.

## Choose VARCHAR or BLOB for text

Text columns are `VARCHAR`. A field that is not valid UTF-8 fails the query, with an error that
names the file and the cell.

Pass `binary := true` to read those fields byte for byte. Nothing is lost to an encoding guess.

The other columns are typed as in the Python tables: decimals, dates and times.

## Read folders and remote files

- Glob patterns are expanded by a private in-memory DuckDB that honours your settings.
- `enable_external_access` and `disabled_filesystems` apply. With `enable_external_access` off,
  a glob pattern is an error.
- A remote pattern such as `s3://bucket/*.835` sees persistent secrets only, not temporary
  `CREATE SECRET` ones.
- Plain paths and lists are read through your own file system and secrets.
- DuckDB-WASM expands no pattern: its file system cannot list the files a page registered, so
  `read_x12` refuses a pattern there with that reason. List the files instead.
