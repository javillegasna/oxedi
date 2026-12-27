# Sharing data without patient information

An 835 names the patient: name, member id, claim number and service dates. Pass a mask to
oxedi and it replaces those values in the tables, and in the diagnostics that quote them, with
tokens and coarser dates. You can then share the tables, attach them to a ticket or build
synthetic test files from them.

```python
import oxedi

mask = oxedi.Mask("a-secret-of-at-least-16-bytes", dates=oxedi.DateMode.YEAR)
result = oxedi.parse_file("remittance.835", mask=mask)
```

## What is masked

The spec classifies every column of the 835 tables: 22 are hidden under a mask, and the other 48
are declared clear, so a mask leaves them as read. The list below is the built-in spec's. A patched
spec can flag others (see [Customizing the spec](../customize/spec.md#classify-columns)). The
`edi_835_parser` tables are masked by the same kinds (see
[Migrating from edi-835-parser](../migrating-from-edi-835-parser.md#share-data-without-patient-information)).

| Table | Column | Kind |
|---|---|---|
| `payments` | `payer_technical_contact_name` | name |
| `payments` | `trace_number`, `payer_technical_contact_number` | id |
| `payments` | `payee_id`, `payee_address`, `payee_city` | id |
| `payments` | `payment_date`, `production_date` | date |
| `claims` | `patient_last_name`, `patient_first_name` | name |
| `claims` | `patient_id`, `claim_id`, `payer_control_number`, `group_number`, `rendering_provider_id` | id |
| `claims` | `statement_from`, `statement_to` | date |
| `services` | `line_item_control_number` | id |
| `services` | `service_date` | date |
| `provider_adjustments` | `provider_id`, `reference_id` | id |
| `provider_adjustments` | `fiscal_period_date` | date |

The payee's address and city, the payment date, the production date and the fiscal period
date are hidden because they may identify someone, not because they are known to be patient data. The payee's zip is not hidden: a token does not fit
the element.

A name or an id becomes 16 lowercase hexadecimal characters: the first 8 bytes of an HMAC-SHA256
of the message `kind`, a zero byte, then the value (`kind` is `name` or `id`), keyed with your key,
so a token can be reproduced from the key. Two consequences follow:

- The same value and key always give the same token, so a masked `patient_id` still joins the
  same patient across claims and files.
- Without the key the original cannot be recovered from a token.

An empty value stays empty, and a missing value stays null.

The ordinals are not masked: `row`, the reference columns (`payment`, `claim`, `service`) and the
`edges` table read as they do without a mask, so the tables still join. They say how many
claims and services a file holds and which sits in which, and nothing about the patient.

### Ask a spec what a mask hides

`spec.classification()` gives one row per column of the spec's tables (`oxedi.TableSet.ALL` adds
the automatic tables, `parties` and `party_ids`): its `type`, its `state` (`clear`, `masked`, or `by_row` for
a party's name and id, which each row's codes decide), the `kind` a masked column takes (`name`,
`id`, `date`, or `empty` for a number or a time, which comes out null; under
`DateMode.KEEP` a masked date stays as read) and `by`, who decided: the
`package` that wrote a word, the party `block`, the `structure` of the file, `nobody` for a
column with no word, which is hidden by its type, or the `row_codes`.

```python
import pyarrow as pa

rows = pa.table(oxedi.Spec.builtin().classification()).to_pylist()
masked = [(row["table"], row["column"], row["kind"]) for row in rows if row["state"] == b"masked"]
print(len(masked), masked[0])
```

```text
22 (b'claims', b'claim_id', b'id')
```

The diagnostics are masked too. A diagnostic's datum is shown as written only at a place the
spec declares clear in every occurrence of that segment: in each one a column written `clear`
reads it, with no condition or only that occurrence's one code, and no column reads it with a
kind. Anywhere else the datum is masked by the kind a column reads it with, else by its element's
type: a token, or a date reduced to its year unless the mode keeps dates. The datum of a diagnostic
that names no element, or of a balance diagnostic, is a token. A rule's text still states what it
compares (a balance's amounts, the envelope's control numbers and counts, an unknown segment's
id), which are not patient data in the built-in specs, and a `LengthOutOfRange` diagnostic the
length of the original value. With
`dates=oxedi.DateMode.SHIFT`, a date inside a diagnostic is reduced to its year.

A spec that flags no column, such as the 837P built-in, says nothing
about where patient data sits. With a mask, every datum its diagnostics quote is then a token,
codes, amounts and the envelope's control numbers and counts included; a rule's text still states what it compares.

### Automatic tables

The [automatic tables](../python/reading.md#read-every-element-automatic-tables) hold every element
of the file, and the spec says which of them is patient data only where a party sits. A column that
reads a party's entity code or id qualifier, or the name and first name of a party whose role the
spec fixes, by the way its row is matched, to one the block names as not the patient (a provider,
a payer, the submitter), is read as written; the name
of any other party is masked as a name, and every party's id is masked, since the file, not the
spec, writes which kind of id it is. The 837P's diagnostics stay fully hidden: what the block says
of a column opens no place a diagnostic may quote. A mask treats every other automatic column as
sensitive:

| Column holds | Masked as |
|---|---|
| Text | a token, as for a name or an id |
| A date | by the mask's `dates` mode |
| Any other value (an amount, a number, a time) | empty |

`row`, `segment` and the reference columns are not masked, so the tables still join.

```python
masked = oxedi.parse_file("claims.837", mask=mask, tables=oxedi.TableSet.ALL)
claims = masked.tables["2300"].to_polars()
print(claims.select("row", "2000B", "claim_information_clm01", "claim_information_clm02"))
```

```text
shape: (2, 4)
┌─────┬───────┬─────────────────────────┬─────────────────────────┐
│ row ┆ 2000B ┆ claim_information_clm01 ┆ claim_information_clm02 │
│ --- ┆ ---   ┆ ---                     ┆ ---                     │
│ i64 ┆ i64   ┆ binary                  ┆ decimal[38,2]           │
╞═════╪═══════╪═════════════════════════╪═════════════════════════╡
│ 1   ┆ 1     ┆ b"94cf9a93a025c2f2"     ┆ null                    │
│ 2   ┆ 2     ┆ b"5e45683defd4c102"     ┆ null                    │
└─────┴───────┴─────────────────────────┴─────────────────────────┘
```

The claim id became a token and the claim's charge amount is empty. A date that the file holds as
text is a token too, until the spec says it is a date.

### Parties

The `parties` table hides a party's `name`, `first_name` and `id` by what the block says its entity
code and id qualifier are. Its other columns stay as read. `party_ids` hides `id` by the same rule, with the qualifier of the `REF` that holds it for an id of a `REF` in the loop the party opens.

| Entity code | Id qualifier | `name`, `first_name` | `id` |
|---|---|---|---|
| names a patient | any | token | token |
| not named by the block | any | token | token |
| not the patient's | names a patient, or not named | as read | token |
| not the patient's | not the patient's | as read | as read |

A name in `parties` is masked as a name: its token is the one a column flagged `name` gives, such
as `claims.patient_last_name`, and the one the automatic table of its loop gives.

### Elements that repeat

A [list column](reading.md#elements-that-repeat) that a mask hides is null in every row, with no
token for its items. One the spec marks `clear` reads as without a mask.

### The structure of the file

The `segments` and `elements` tables of [`oxedi.read_table`](reading.md#read-one-table-alone) hold
no masked value: with a mask, `segments` has no `raw` column and `elements` has no `start`, `end`
or `value` column.

```python
from pathlib import Path

segments = oxedi.read_table(Path("remittance.835").read_bytes(), "segments", mask=mask)
print(segments.columns)
```

```text
['segment', 'id', 'start', 'end', 'loop', 'loop_ordinal']
```

`result.document` is never masked: see [What is not masked](#what-is-not-masked).

## Choose what a mask shows and hides

`Mask.with_columns(spec, show=..., hide=...)` returns a copy of the mask that also shows and
hides the columns you name, each written `table.column`, of a declared or automatic table of
`spec`:

- A column to **show** reads as without a mask. Only its own cells: another column or table that
  holds the same value (the `parties` table, an automatic column) stays masked, and so does every
  diagnostic that quotes it.
- A column to **hide** is masked by its type, whatever the spec says: text becomes a token, a date
  follows `dates`, and any other value is empty. So is every other column that reads the same
  element, and a diagnostic that quotes a value there quotes the masked form. Under
  `dates=DateMode.KEEP` a hidden date is kept.

A list never makes a diagnostic quote more than the mask without lists does. It never touches
`parties` and `party_ids`, whose names and ids follow the block's codes, nor a column that holds
structure (`row`, `segment`, a reference or an envelope control number): listing one is accepted
and changes nothing.

```python
spec = oxedi.Spec.builtin()
mask = oxedi.Mask("a-secret-of-at-least-16-bytes").with_columns(
    spec,
    show=["claims.patient_id", "payments.payer_name"],
    hide=["claims.charge_amount"],
)
result = oxedi.parse_file("remittance.835", spec=spec, mask=mask)
print(result.shown, result.tables["claims"].shown, result.tables["payments"].shown)
```

```text
['claims.patient_id'] ['claims.patient_id'] []
```

`shown` says which columns a reading made readable on purpose: the listed columns it showed that
the spec masks, as sorted `table.column` names. `payments.payer_name` is clear in the built-in
spec, so showing it changes nothing and `shown` leaves it out. The result of `parse`, a `stream`,
the tables and each table have `shown`; without a mask or without lists it is empty. Check it
before you share what you read.

A name with no dot, a table or a column the spec does not have, a column of `parties`,
`party_ids` or `edges` (each row's codes decide those, or they hold the structure), and a name in
both lists raise `ValueError` when the mask is built. A list applies by table and column name:
read with another spec, it applies to that spec's column of the same name, whatever it reads
there, and a name that spec lacks changes nothing, without an error. Hides are not reported
anywhere.

## Choose what happens to dates

| `dates` | Result |
|---|---|
| `DateMode.YEAR` (default) | January 1 of the same year. |
| `DateMode.SHIFT` | A claim and its service lines move by the same number of days, between -182 and +183 and never 0, derived from the key and the claim's patient id. Intervals inside a claim are kept. |
| `DateMode.KEEP` | The date is unchanged. |

A claim with no patient id cannot be shifted: its dates and those of its service lines fall back
to `DateMode.YEAR`.

```python
import polars as pl

key = "a-secret-of-at-least-16-bytes"
for dates in (oxedi.DateMode.YEAR, oxedi.DateMode.SHIFT):
    result = oxedi.parse_file("remittance.835", mask=oxedi.Mask(key, dates=dates))
    claims = result.tables.to_polars()["claims"]
    print(dates, claims.select(pl.col("patient_last_name").cast(pl.String), "statement_from").row(0))
```

```text
DateMode.YEAR ('3955b11ab0c58e93', datetime.date(2024, 1, 1))
DateMode.SHIFT ('3955b11ab0c58e93', datetime.date(2024, 4, 26))
```

## The key

The key is bytes or text of at least 16 bytes. A shorter one raises `ValueError`
("the mask key must be at least 16 bytes long; got 5"). There is no default key, so a mask
never exists by accident.

Keep the key out of the files you share, and reuse it when you need the same token for the same
patient in another run.

`oxedi.parse`, `oxedi.parse_file`, `oxedi.stream` and `oxedi.read_table` all take `mask=` and
mask the same way.

## Validate with pyx12

`oxedi.pyx12.validate` takes `mask=` too. A finding gets its value masked as `parse` masks its
own diagnostics. In pyx12's message, that value and every value of the segment the finding points
at that sits at a place not declared clear are replaced by their masked forms, also when
the finding names no element (pyx12's "Segment CLP*... not found" quotes the claim id). A value
of 4 characters or more is replaced wherever it occurs. A shorter one is replaced only where it
stands apart: the character on each side is the edge of the message, a character that is not an
ASCII letter or digit (an accented letter or `-` counts), or part of another replaced value. So a
name `D` leaves the word `Data` as written. Short values that overlap or touch are replaced as one
group when the group stands apart, so initials `D` and `J` in `*DJ*` are both replaced. A short
value glued to letters or digits that are not flagged values stays: with `XAB` and `ABYZ`
flagged, `QXABYZ` keeps `QX`. The rule can also mask too much: initials `A` and `N` replace the
`AN` of pyx12's "type AN". The
findings, their order and where they point stay the same as without the mask. `validate` takes
`spec=` too: it masks the places that spec flags (the built-in spec of the file's version when it
is omitted), so a column only a patched spec flags is masked by `validate(..., mask=, spec=patched)`
as by `parse(..., spec=patched, mask=)`; the same spec gives the findings' loop paths. This example
writes an invalid claim date into the example file:

```python
from pathlib import Path
from oxedi.pyx12 import validate

data = Path("remittance.835").read_bytes().replace(b"DTM*232*20240105", b"DTM*232*20240230")
for d in validate(data, mask=oxedi.Mask(key)):
    print(d.code, d.datum, d.rule)
```

```text
8 b'46891844d3db70db' Data element "Claim Date" (DTM02) contains an invalid date (46891844d3db70db) (ELE_8_invalid_date) (reported by pyx12, code 8)
```

pyx12 still reads the original file: the mask hides what `validate` returns, not what pyx12 is
given. A pyx12 message about a length still states the length of the original value. When pyx12
raises an exception, its finding keeps the exception's type and leaves out its text, which could
quote any value of the file: `could not finish validating: ValueError, whose message is not shown
with a mask; ...`, or `its error tree could not be read (ValueError, whose message is not shown
with a mask)` when pyx12's error output cannot be read. The rest of that finding, which says which
segment pyx12 was processing, is oxedi's own text and is never rewritten, so its segment numbers
stay readable; its datum is masked like any other. The finding for a file pyx12 refuses to read
quotes pyx12's own error text, which can hold the ISA line, and is masked like any pyx12 message; its datum is a token, as it names no element.

## Use it in SQL

`read_x12` takes `mask_key` and `mask_dates` (`'year'`, `'shift'` or `'keep'`). A NULL key is
refused, and `mask_dates` without `mask_key` is an error.

```sql
SET VARIABLE mask_key = 'a-secret-of-at-least-16-bytes';

SELECT patient_last_name, statement_from
FROM read_x12('remittance.835', mask_key := getvariable('mask_key'), mask_dates := 'year')
LIMIT 2;
```

```text
┌───────────────────┬────────────────┐
│ patient_last_name │ statement_from │
│      varchar      │      date      │
├───────────────────┼────────────────┤
│ 3955b11ab0c58e93  │ 2024-01-01     │
│ d3f178c62386ae55  │ 2024-01-01     │
└───────────────────┴────────────────┘
```

`mask_show` and `mask_hide` are the lists of [`Mask.with_columns`](#choose-what-a-mask-shows-and-hides),
each a list of `'table.column'` names checked against the spec of the call, and they give the
rows the Python mask gives. Either list without `mask_key` is an error, and SQL has no `shown`:

```sql
SELECT patient_last_name, charge_amount
FROM read_x12('remittance.835', mask_key := getvariable('mask_key'),
              mask_show := ['claims.patient_last_name'], mask_hide := ['claims.charge_amount'])
LIMIT 2;
```

```text
┌───────────────────┬───────────────┐
│ patient_last_name │ charge_amount │
│      varchar      │ decimal(38,2) │
├───────────────────┼───────────────┤
│ DOE               │          NULL │
│ ROE               │          NULL │
└───────────────────┴───────────────┘
```

The tables about the file itself are masked as in Python: see
[The structure of the file](#the-structure-of-the-file).

!!! warning "A literal key stays in the query history"
    A key written in the SQL text can appear in `EXPLAIN ANALYZE` output, in the `LINE 1:`
    excerpt of an error message and in your client's query history. `SET VARIABLE` with a
    literal, as above, keeps it in the history too. Pass the key as a prepared-statement
    parameter instead, so it never enters the SQL text:

    <!-- docs-test: skip needs the DuckDB extension loaded in the connection -->
    ```python
    import duckdb

    con = duckdb.connect()                    # with the oxedi extension loaded
    rows = con.execute(
        "SELECT patient_last_name FROM read_x12(?, mask_key := ?, mask_dates := ?)",
        ["remittance.835", key, "shift"],
    ).fetchall()
    ```

## What is not masked

- **The raw file.** `result.document` and every `Segment` keep the original bytes, because oxedi
  never changes them. Do not share `result.document.write()`.
- **The columns declared clear.** The payer's name, address and ids, the payee's name, state and zip,
  the rendering provider's name, the `receiver_id`, and the codes, amounts and qualifiers are read as they are in the
  declared tables. In an automatic table only a party's codes and the name of a party whose role
  the spec fixes to one the block names as not the patient are read as they are; every other value
  is masked.

With the default `dates=oxedi.DateMode.YEAR`, this follows the HIPAA Safe Harbor identifiers that
appear in the tables: names, member and claim numbers, and dates reduced to the year.
`DateMode.SHIFT` and `DateMode.KEEP` do not remove dates the way Safe Harbor requires. It is not a
legal de-identification determination. Free text, rare combinations of values and the data you add yourself are still
yours to review.

## Make synthetic test files

Masked tables are valid input for the writer, so you can turn a real file into a shareable one:

```python
import datetime
import oxedi

result = oxedi.parse_file("remittance.835", mask=oxedi.Mask(key))
envelope = oxedi.Envelope(
    sender_id="ACMEPAYER",
    receiver_id="SUNRISECLINIC",
    date=datetime.date(2024, 1, 10),
    time=datetime.time(9, 0),
    usage_indicator="T",
)
data = oxedi.write(result.tables.to_polars(), envelope, spec=result.spec)
print(oxedi.parse(data).diagnostics)
```

```text
[]
```

## In the browser

The [viewer](../start/viewer.md) has a **Mask patient data** switch, on when the page opens, that
reads the file with the same mask; its page says what each view shows while it is on.
