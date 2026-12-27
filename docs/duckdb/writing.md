# Writing with COPY

`COPY ... TO ... (FORMAT x12, ...)` writes an 835 from SQL. It uses the same writer as the
Python package's `oxedi.write`. For the same tables and envelope, the file is byte for byte
what `oxedi.write` gives.

`FORMAT edi835` is the same format under its earlier name. It stays, with the same options and
the same file, so a statement that gives it needs no change.

## Write a file

The query you copy returns **one `STRUCT` column**:

- Its fields are named after the spec's tables.
- Each field is a list of structs: one struct per row, with the table's columns as fields.

This example reads the tables of a file into temporary tables:

```sql
CREATE TEMP TABLE payments AS FROM read_x12('remittance.835', table_name := 'payments');
CREATE TEMP TABLE claims AS FROM read_x12('remittance.835', table_name := 'claims');
CREATE TEMP TABLE services AS FROM read_x12('remittance.835', table_name := 'services');
CREATE TEMP TABLE adjustments AS FROM read_x12('remittance.835', table_name := 'adjustments');
CREATE TEMP TABLE provider_adjustments AS
  FROM read_x12('remittance.835', table_name := 'provider_adjustments');
```

Then it writes them back:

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

The new file reads back like any other:

```sql
SELECT count(*) AS claims, sum(payment_amount) AS paid FROM read_x12('out.835');
```

```text
┌────────┬───────────────┐
│ claims │     paid      │
│ int64  │ decimal(38,2) │
├────────┼───────────────┤
│      4 │        720.00 │
└────────┴───────────────┘
```

- `payments`, `claims` and the rest can be any tables or views with those names. Build them in
  SQL, or read them from a file as above and change them before writing.
- Temporary tables, views and the open transaction are visible.
- The lists of several rows of the query concatenate into one interchange.
- A table left out has no rows. A column left out is null.
- Each row's parent comes from its reference columns (`payment`, `claim`, `service`), which hold
  the parent's `row`. You may add the `edges` table as a field; see
  [Write with the edges](#write-with-the-edges).
- In DuckDB-WASM, register the target and `tmp_<target>` as empty buffers before the `COPY`
  (`db.registerFileBuffer(name, new Uint8Array(0))`): a file it was not told about starts with a stray byte.

## Options

| Option | Default | Meaning |
|---|---|---|
| `sender_id`, `receiver_id` | required | interchange sender and receiver ids |
| `date`, `time` | required | the interchange date (`DATE`) and time (`TIME` or `TIME_NS`) |
| `sender_qualifier`, `receiver_qualifier` | `'ZZ'` | ISA qualifiers |
| `usage_indicator` | `'P'` | `'P'` production or `'T'` test |
| `control_number` | `1` | first interchange control number |
| `application_sender`, `application_receiver` | the ids | group header sender and receiver codes |
| `delimiters` | `*` `:` `~` `^` | a struct of delimiters (see below) |
| `line_break` | `false` | a line break after each segment |
| `version` | `'5010'` | the built-in spec, `'5010'` or `'4010'` |
| `guide` | the version's first | the built-in spec by its guide, `'X221A1'` (5010) or `'X091A1'` (4010); without `version`, the guide's own version is used |
| `packages` | none | a list of package files, bases first and the top last, to write with instead of a built-in; not with `version` or `guide` |

The options are those of [`oxedi.Envelope`](../python/writing.md#fill-in-the-envelope), with the
same defaults.

`packages` writes with a stack of package files of your own, as
[`read_x12`](reading.md#parameters) reads with one. This writes the tables of
`payments`, `claims`, `services`, `adjustments` and `provider_adjustments` (read above) with the
six files of the 5010 stack, then reads the result back with the same stack:

```sql
COPY (
  SELECT {
    'payments':             (SELECT list(t ORDER BY t."row") FROM payments t),
    'claims':               (SELECT list(t ORDER BY t."row") FROM claims t),
    'services':             (SELECT list(t ORDER BY t."row") FROM services t),
    'adjustments':          (SELECT list(t ORDER BY t."row") FROM adjustments t),
    'provider_adjustments': (SELECT list(t ORDER BY t."row") FROM provider_adjustments t)
  }
) TO 'stacked.835' (FORMAT x12, sender_id 'ACMEPAYER', receiver_id 'SUNRISECLINIC',
                    date DATE '2024-01-10', time TIME '09:00',
                    packages ['packages/oxedi/envelope/005010.json', 'packages/oxedi/dictionary/005010.json', 'packages/oxedi/blocks/005010.json', 'packages/oxedi/transaction-set/005010/835.json', 'packages/oxedi/guide/005010/835/X221A1.json', 'packages/oxedi/views/005010/835/X221A1.json']);
SELECT count(*) AS claims FROM read_x12('stacked.835', packages := ['packages/oxedi/envelope/005010.json', 'packages/oxedi/dictionary/005010.json', 'packages/oxedi/blocks/005010.json', 'packages/oxedi/transaction-set/005010/835.json', 'packages/oxedi/guide/005010/835/X221A1.json', 'packages/oxedi/views/005010/835/X221A1.json']);
```

??? note "Details: the `delimiters` struct"
    Pass a struct such as `{'element': '|', 'repetition': '^'}` with any of `element`,
    `component`, `segment`, `repetition` and `release`. Fields left out keep the
    defaults of the table above: `*`, `:`, `~` and repetition `^`, no release. Give
    `'repetition': NULL` to write without a repetition separator (a 5010 interchange refuses
    that).

    With a `release` character, a value holding the element separator, the component
    separator, the segment terminator or the release character is written with the release
    character before it, for example `A?*B`, instead of being a finding. The values of the
    interchange header and a value holding the repetition separator are still findings.

The ISA has no place for a release character, so a file written with one reads back only when
`read_x12` is given the same `delimiters`. This writes every claim id as `A*B`, which the file
holds as `A?*B`, and reads it back:

```sql
COPY (
  SELECT {
    'payments':             (SELECT list(t ORDER BY t."row") FROM payments t),
    'claims':               (SELECT list(struct_update(t, claim_id := 'A*B') ORDER BY t."row")
                             FROM claims t),
    'services':             (SELECT list(t ORDER BY t."row") FROM services t),
    'adjustments':          (SELECT list(t ORDER BY t."row") FROM adjustments t),
    'provider_adjustments': (SELECT list(t ORDER BY t."row") FROM provider_adjustments t)
  }
) TO 'released.835' (FORMAT x12, sender_id 'ACMEPAYER', receiver_id 'SUNRISECLINIC',
                     date DATE '2024-01-10', time TIME '09:00',
                     delimiters {'repetition': '^', 'release': '?'});
SELECT DISTINCT claim_id FROM read_x12('released.835', delimiters := {'release': '?'});
```

```text
┌──────────┐
│ claim_id │
│ varchar  │
├──────────┤
│ A*B      │
└──────────┘
```

Without `delimiters`, `read_x12` takes the delimiters from the ISA, and `A?*B` splits at the `*`.

## Write with the edges

`edges` is optional. Without it, the reference columns place every row. With it, the writer
checks it and uses it:

- An empty reference column of a loop table takes its value from the edges.
- An edge whose child row is not in your tables is not used, so you may filter rows and keep the
  whole `edges` table.
- An edge whose child row is there and whose parent row is missing, or that disagrees with a
  reference column, fails the `COPY` with its reason.

```sql
COPY (
  SELECT {
    'payments':             (SELECT list(t ORDER BY t."row") FROM payments t),
    'claims':               (SELECT list(t ORDER BY t."row") FROM claims t),
    'services':             (SELECT list(t ORDER BY t."row") FROM services t),
    'adjustments':          (SELECT list(t ORDER BY t."row") FROM adjustments t),
    'provider_adjustments': (SELECT list(t ORDER BY t."row") FROM provider_adjustments t),
    'edges':                (SELECT list(t) FROM read_x12('remittance.835', table_name := 'edges') t)
  }
) TO 'out.835' (FORMAT x12, sender_id 'ACMEPAYER', receiver_id 'SUNRISECLINIC',
                date DATE '2024-01-10', time TIME '09:00');
```

Only a table anchored on a loop takes an empty reference from the edges. `adjustments` and
`provider_adjustments` keep their reference columns: an adjustment with an empty `service` is an
adjustment of the claim.

## When COPY refuses

`COPY` is strict, like `oxedi.write`. The written file is read back with the spec. Every
diagnostic of that read is a finding, and so is anything the writer cannot place:

- A missing required element.
- A code outside its list.
- A row whose parent does not exist or is out of order.
- Money that does not balance.

Any finding fails the `COPY` with the listing `oxedi.WriteError` shows, each finding naming the
table, row and column. Nothing is written. There is no `allow_findings` here yet.
[When the writer refuses a file](../python/when-write-refuses.md) explains findings in detail.

## Write lists

A `LIST` column writes its items as the repetitions of the element, joined with the interchange's
repetition separator. NULL and an empty list write nothing; a NULL or empty item keeps its place
(`A^^B`). The structs of a composite have every field of the column's type, by name, in any order.

## Write from your own tables

The writer asks for the spec's names and nothing else. Tables built elsewhere work when they
follow them.

What the writer tolerates and what it refuses is listed in
[What the writer accepts](../python/own-tables.md#what-the-writer-accepts). It is the same for
`COPY`, with `INTEGER` for `BIGINT` and `ENUM` or `BLOB` for text as the SQL types.

`oxedi_schema()` lists the columns and types of each table, and which columns refer to which
table, without a file; see [See the columns without a file](reading.md#see-the-columns-without-a-file).

To number rows from tables with your own keys, see
[Writing from your tables](../python/own-tables.md#translate-your-keys) (SQL tab).
[Types and limits](limits.md) lists the accepted types per column.
