# Migrating to 0.7

Code that only calls `oxedi.parse(data)` and reads `result.tables` keeps working. The table says
what else changed; each row has its section below, with the 0.6 code and the 0.7 code side by
side. Every other change is in the
[changelog](https://github.com/javillegasna/oxedi/blob/master/CHANGELOG.md).

| If your 0.6 code | In 0.7 |
|---|---|
| calls `count_claims()`, `count_patients()`, `sum_payments()`, `payer` or `payee` | [`result.summary("count_claims")`](#summaries-are-read-by-name) |
| gives `Mask` `dates="shift"` (or another text) | [`dates=oxedi.DateMode.SHIFT`](#mask-dates-are-a-datemode) |
| passes `None` to `spec`, `delimiters`, `by` or an `Envelope` field | [leave the argument out](#none-is-no-longer-the-default) |
| writes its own spec or patch with `"required"` or an occurrence's `codes` | [`"usage"` and `elements`](#your-own-specs-usage-and-elements) |
| installs `oxedi[test]`, uses pyx12 before 4.1 or `EDI_835_PARSER_PATCH` | [smaller breaks](#smaller-breaks) |

The examples share this setup:

```python
import datetime
from pathlib import Path

import oxedi

data = Path("remittance.835").read_bytes()
key = "a-secret-of-at-least-16-bytes"
envelope = oxedi.Envelope(
    sender_id="ACMEPAYER",
    receiver_id="SUNRISECLINIC",
    date=datetime.date(2024, 1, 10),
    time=datetime.time(9, 0),
)
```

## Summaries are read by name

The spec declares its summaries, and `result.summary(name)` reads any of them.

Before (0.6):

```text
result = oxedi.parse(data)
result.count_claims()
result.payer["name"]
```

Now (0.7):

<!-- docs-test: skip 0.7 only: 0.8 removes Result.summary, the next block runs -->
```python
result = oxedi.parse(data)
result.summary("count_claims")
result.summary("payer")["name"]
```

A spec patch that removes a table or column a summary reads must remove that summary too (set it
to `None`); otherwise `Spec.patch` raises `SpecError` naming the summary.

0.8 removes summaries: `Result.summary` is gone and a spec with a `summaries` key fails to load (see
[Migrating to 0.8](migrating-to-0.8.md#summaries-are-gone)). Read the tables instead, in 0.7 too:

```python
import polars as pl

result = oxedi.parse(data)
claims = result.tables["claims"].to_polars()
payments = result.tables["payments"].to_polars().with_columns(pl.col(pl.Binary).cast(pl.String))
claims.height
payments["payer_name"][0]
```

`claims["patient_id"].drop_nulls().n_unique()` counts the patients, and
`payments["total_payment_amount"].sum()` adds the payments as a `Decimal`.

## `Mask` dates are a `DateMode`

Before (0.6):

```text
masked = oxedi.parse(data, mask=oxedi.Mask(key, dates="shift"))
```

Now (0.7):

```python
masked = oxedi.parse(data, mask=oxedi.Mask(key, dates=oxedi.DateMode.SHIFT))
```

The modes are `DateMode.YEAR`, `DateMode.SHIFT` and `DateMode.KEEP`. A text raises `TypeError`.

## `None` is no longer the default

Passing `None` raises `TypeError`. Leave the argument out to get the default.

Before (0.6):

```text
result = oxedi.parse(data, spec=None, delimiters=None)
batches = list(oxedi.stream(data, by=None))
written = oxedi.write(result.tables, envelope, spec=None)
```

Now (0.7):

```python
result = oxedi.parse(data)
batches = list(oxedi.stream(data))
written = oxedi.write(result.tables, envelope)
```

An envelope field left out reads back as its default instead of `None`:

```python
assert envelope.application_sender == oxedi.GroupAuto.FROM_INTERCHANGE  # 0.6: None
```

Each default has a name, for code that wants to write it out: `spec=oxedi.SpecAuto.FROM_FILE`
and `delimiters=oxedi.DelimitersAuto.FROM_HEADER` in `parse`, `by=oxedi.ByAuto.INNERMOST_ENVELOPE`
in `stream`, and `spec=oxedi.TablesAuto.FROM_TABLES` in `write`.

## Your own specs: `usage` and `elements`

Only for code that writes a spec or a patch. An element's `required` key is refused, true or
false: write `"usage": "required"`, or drop `"required": false` (`situational` is the default).
An occurrence's `codes` move under `elements`, one entry per position.

Before (0.6):

```text
{"segments": {"CLP": {"elements": {"7": {"required": true}}}}}
{"loops": {"2100": {"occurrences": {"patient_name": {"codes": {"8": ["MI"]}}}}}}
```

Now (0.7):

```python
spec = oxedi.Spec.builtin().patch({
    "segments": {"CLP": {"elements": {"7": {"usage": "required"}}}},
    "loops": {"2100": {"occurrences": {"patient_name": {"elements": {"8": {"codes": ["MI"]}}}}}},
})
```

An occurrence that lists a code its element leaves out is refused. A whole spec whose envelope
loops state no `control.fields` writes the sender, receiver, date and time empty: copy the
`fields` of `oxedi/envelope/005010`. Every old key and what to write now is in
[From the old keys to the new](customize/packages.md#from-the-old-keys-to-the-new).

## Smaller breaks

- **The `test` extra is gone.** `pip install "oxedi[test]"` no longer resolves; contributors run
  `make venv`.
- **pyx12 4.1 or later.** `oxedi[pyx12]` requires it. Until pyx12's JSON output carries them,
  errors inside the envelope segments (ISA, GS, ST, SE, GE, IEA) are not reported. See
  [Validating with pyx12](python/pyx12.md).
- **The edi-835-parser spec.** `oxedi._core.EDI_835_PARSER_PATCH` is removed; load the spec with
  `oxedi.edi_835_parser.spec()`.
- **No `UnwrittenValue` finding.** The writer writes every column where the reader reads it, so a
  write finding never has that kind.
- **DuckDB extension 0.3.** `COPY`'s `release` option escapes the values that hold a delimiter
  instead of reporting them, and refuses a `release` that is a letter, a digit, whitespace or
  equal to another delimiter.

```python
import oxedi.edi_835_parser

compat = oxedi.edi_835_parser.spec()
```
