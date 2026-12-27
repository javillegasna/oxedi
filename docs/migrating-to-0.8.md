# Migrating to 0.8

Code that only calls `oxedi.parse(data)` on an 835 and reads the columns of `result.tables` by name
keeps working. The table says what else changed; each row has its section below, with the 0.7 code
and the 0.8 code side by side. Every other change is in the
[changelog](https://github.com/javillegasna/oxedi/blob/master/CHANGELOG.md).

| If your 0.7 code | In 0.8 |
|---|---|
| calls `result.summary(...)`, or loads a spec with `summaries` | [read the table](#summaries-are-gone) |
| selects a row by its `row` number, or uses `row` or a reference as a position | [rows count from 1](#rows-count-from-1) |
| calls `Spec.builtin("4010")` | [`Spec.builtin(oxedi.Version.V4010)`](#specbuiltin-takes-a-version) |
| gives `oxedi.Delimiters(...)` without `repetition` | [`^` is the default; pass `repetition=None` for none](#delimiters-have-a-repetition-separator) |
| writes its own spec with a table or loop named `file`, `segments`, `row` or another reserved name | [rename it](#reserved-names-in-your-own-specs) |
| reads an 837 or another transaction set | [an 837P has its own tables; the others are refused](#a-file-that-is-not-an-835) |
| passes a mask | [more columns are hidden](#a-mask-hides-more) |
| goes over every table, lists package files by hand or builds on the Rust core | [smaller breaks](#smaller-breaks) |
| reads or writes with the DuckDB extension | [the changes in SQL](#sql-the-duckdb-extension-04) |

The examples share this setup:

```python
import datetime
from pathlib import Path

import oxedi
import polars as pl

data = Path("remittance.835").read_bytes()
key = "a-secret-of-at-least-16-bytes"
envelope = oxedi.Envelope(
    sender_id="ACMEPAYER",
    receiver_id="SUNRISECLINIC",
    date=datetime.date(2024, 1, 10),
    time=datetime.time(9, 0),
)
```

## Summaries are gone

`Result.summary` is removed: a count, a sum or a payer is a query on a table.

Before (0.7):

```text
result.summary("count_claims")
result.summary("count_patients")
result.summary("sum_payments")
result.summary("payer")["name"]
```

Now (0.8):

```python
result = oxedi.parse(data)
claims = result.tables["claims"].to_polars()
payments = result.tables["payments"].to_polars()

claims.height
claims["patient_id"].drop_nulls().n_unique()
payments["total_payment_amount"].sum()  # a Decimal
payments["payer_name"].cast(pl.String)[0]
```

The fields of `summary("payer")` and `summary("payee")` are the `payer_*` and `payee_*` columns of
`payments`. A spec or a patch with a `summaries` key fails to load with an error that names the
key: delete it. `oxedi.edi_835_parser` keeps `count_claims()`, `count_patients()`,
`sum_payments()`, `payer` and `payee`.

## Rows count from 1

`row` is the ordinal of the row in the file, from 1. The reference columns (`payment`, `claim`,
`service`) hold the `row` of the parent, so they count from 1 too. A join of a reference to the
parent's `row` needs no change.

Before (0.7):

```text
first = claims.filter(pl.col("row") == 0)
parent = claims.row(services["claim"][0], named=True)
```

Now (0.8):

```python
services = result.tables["services"].to_polars()

first = claims.filter(pl.col("row") == 1)
parent = claims.row(by_predicate=pl.col("row") == services["claim"][0], named=True)
```

Tables of your own that you write follow the same rule. A table without a `row` column numbers its
rows from 1, so the references to it count from 1.

Before (0.7):

```text
my_claims = my_claims.with_row_index("row")
```

Now (0.8):

```python
my_claims = claims.drop("row")
my_claims = my_claims.with_row_index("row", offset=1)
```

The messages of errors and findings name a position as `row index N`, from 0, and a value of the
column as `"row" N`. `WriteFinding.row` is still the position, from 0.

## `Spec.builtin` takes a `Version`

A version given as text raises `TypeError`.

Before (0.7):

```text
spec = oxedi.Spec.builtin("4010")
```

Now (0.8):

```python
spec = oxedi.Spec.builtin(oxedi.Version.V4010)
```

## Delimiters have a repetition separator

`oxedi.Delimiters()` had no repetition separator; now it is `^`, as in
`oxedi.Envelope.DEFAULT_DELIMITERS`. This matters only when you give the delimiters by hand, for a
file that has no repetition separator and holds `^` in its data.

Before (0.7):

```text
delimiters = oxedi.Delimiters(element=b"|")
```

Now (0.8):

```python
delimiters = oxedi.Delimiters(element=b"|", repetition=None)
```

## Reserved names in your own specs

Only for code that writes a spec or a patch. A spec that uses one of these names is refused when it
loads, with an error that names it. Rename the table or the loop.

| Name | Refused as |
|---|---|
| `diagnostics`, `file`, `segments`, `elements`, `*` | a table, or a loop that repeats or has no parent |
| `edges` | a table, a table's `ref`, or a loop that repeats or has no parent |
| `row`, `segment` | a loop that repeats or has no parent |
| `loop` | a column, a table's `ref`, or a loop that repeats or has no parent |

Before (0.7):

```text
spec = oxedi.Spec.builtin().patch({"tables": {"segments": {
    "loops": ["2000"], "columns": {"number": {"segment": "LX", "element": 1}},
}}})
```

Now (0.8):

```python
spec = oxedi.Spec.builtin().patch({"tables": {"claim_groups": {
    "loops": ["2000"], "columns": {"number": {"segment": "LX", "element": 1, "phi": "clear"}},
}}})
```

## A file that is not an 835

0.7 read an 837 as an 835, with a diagnostic for almost every segment. In 0.8 a professional claim
(837P, `005010X222A1`) is read with its own spec, so `result.tables` has no `claims`: ask for every
table, and its claims are in `2300`.

```python
result = oxedi.parse_file("claims.837", tables=oxedi.TableSet.ALL)
result.tables["2300"].to_polars()["claim_information_clm01"]
```

A file whose version and transaction set are both foreign to the spec raises `ParseError`, as an
837P read with the 835's spec does:

```python
try:
    oxedi.parse_file("claims.837", spec=oxedi.Spec.builtin())
except oxedi.ParseError as error:
    print(error)
```

See [Read every element](python/reading.md#read-every-element-automatic-tables).

## A mask hides more

Nothing raises here, so check what your masked output holds.

- Eleven more columns of the 835 tables are hidden, such as `payments.trace_number`,
  `payments.payment_date` and `claims.rendering_provider_id`. The whole list is in
  [What is masked](python/without-patient-data.md#what-is-masked).
- A column of your own spec with no `phi` is hidden by its type. In 0.7 it was shown.
- The tables of `oxedi.edi_835_parser`'s spec hide names, ids, addresses, cities and dates. In 0.7
  they hid none.
- With `DateMode.SHIFT`, a patient whose dates did not move now moves by 183 days.

Before (0.7), `trace_number` was shown:

```text
result = oxedi.parse(data, mask=oxedi.Mask(key))
```

Now (0.8), name the columns to show:

```python
mask = oxedi.Mask(key).with_columns(oxedi.Spec.builtin(), show=["payments.trace_number"])
result = oxedi.parse(data, mask=mask)
assert result.shown == ["payments.trace_number"]
```

In your own spec, write `"phi": "clear"` on a column that holds no patient data:

```python
spec = oxedi.Spec.builtin().patch({"tables": {"claims": {"columns": {
    "contract_class": {"segment": "REF", "where": {"1": "CE"}, "element": 2, "phi": "clear"},
}}}})
```

## Smaller breaks

- **One more table.** `result.tables` ends with [`edges`](python/reading.md#follow-the-edges). Code
  that goes over every table meets it. Written with the others, it is checked against the reference
  columns: leave it out when you change a reference or renumber a parent.
- **Your own list of package files.** The 5010 stack has one more package: add
  `oxedi/blocks/005010` to a pool written by hand. `oxedi.Spec.builtin_packages()` includes it. A whole
  spec made from `Spec.builtin().to_json()` and wrapped as one package lists `blocks` in its `layers`.
- **More diagnostics.** A file can get a diagnostic 0.7 did not report: a broken syntax rule
  (`SyntaxRuleBroken`) or an element the guide requires at one place. `oxedi.write` reports them as
  findings.
- **A spec that cannot keep a syntax rule.** A spec of your own that writes one side of a rule and
  not the other is refused for writing. See
  [the refusal and its remedy](python/when-write-refuses.md#a-spec-that-cannot-keep-a-syntax-rule).
- **The Rust core.** The crate is not published. Code built on its source loses the `summary`
  module, `read_tree`, `Segment::write_to` and `element::split_raw`; the
  [changelog](https://github.com/javillegasna/oxedi/blob/master/CHANGELOG.md) lists the rest.

## SQL: the DuckDB extension 0.4

`read_835` and `FORMAT edi835` stay and need no change. `read_x12` and `FORMAT x12` are the same
function and format under the names the documentation now uses.

| If your query | In 0.4 |
|---|---|
| selects a row by its number, `WHERE "row" = 0` | add 1: rows and references count from 1 |
| writes with `COPY` tables that have no `row` column | the references to their rows count from 1 |
| filters diagnostics on `origin = 'read_835'` | the value is `'read_x12'`, whichever name you call |
| reads an 837P | give `transaction := '837'`; without it the file is refused, also with `ignore_errors` |
| gives `mask_key` | the same columns are hidden as [in Python](#a-mask-hides-more); `mask_show` names the ones to show |
| gives `packages` | add `blocks/005010.json` for the 5010 stack, and rename a table with a [reserved name](#reserved-names-in-your-own-specs) |

Before (0.3):

```text
SELECT claim_id FROM read_835('remittance.835') WHERE "row" = 0;
```

Now (0.4):

```sql
SELECT claim_id FROM read_x12('remittance.835') WHERE "row" = 1;

SELECT claim_information_clm01 FROM read_x12('claims.837', transaction := '837');
```
