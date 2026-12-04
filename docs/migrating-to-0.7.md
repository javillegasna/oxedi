# Migrating to 0.7

oxedi 0.7 breaks the Python API in a few places and changes the format of a custom spec once.
This page lists each break with the code before and after. Every other change is in the
[changelog](https://github.com/javillegasna/oxedi/blob/master/CHANGELOG.md).

```python
import datetime
from pathlib import Path

import oxedi

data = Path("remittance.835").read_bytes()
```

## Summaries are read by name

`Result.count_claims()`, `count_patients()`, `sum_payments()`, `payer` and `payee` are removed. The
spec now declares its summaries, and `Result.summary(name)` reads any of them.

```text
# 0.6
result.count_claims()
result.payer["name"]
```

```python
result = oxedi.parse(data)
print(result.summary("count_claims"), result.summary("sum_payments"))
print(result.summary("payer")["name"])
```

A spec patch that removes a table or column a summary reads must now remove the summary too, with
`null` (`None` in Python); otherwise `Spec.patch` raises `SpecError` naming the summary.

## `Mask` takes a `DateMode`

`dates` is an `oxedi.DateMode` instead of a text; a text raises `TypeError`.

```text
# 0.6
oxedi.Mask(key, dates="shift")
```

```python
key = "a-secret-of-at-least-16-bytes"
masked = oxedi.parse(data, mask=oxedi.Mask(key, dates=oxedi.DateMode.SHIFT))
```

## Typed defaults instead of `None`

`spec`, `delimiters` and `stream`'s `by` default to typed values, and passing `None` raises
`TypeError`. Leave the argument out, or pass the default by its name:

```text
# 0.6
oxedi.parse(data, spec=None, delimiters=None)
oxedi.Envelope(..., application_sender=None, delimiters=None)
oxedi.write(tables, envelope, spec=None)
```

```python
result = oxedi.parse(data, spec=oxedi.SpecAuto.FROM_FILE, delimiters=oxedi.DelimitersAuto.FROM_HEADER)
batches = list(oxedi.stream(data, by=oxedi.ByAuto.INNERMOST_ENVELOPE))

envelope = oxedi.Envelope(
    sender_id="ACMEPAYER",
    receiver_id="SUNRISECLINIC",
    date=datetime.date(2024, 1, 10),
    time=datetime.time(9, 0),
)
assert envelope.application_sender == oxedi.GroupAuto.FROM_INTERCHANGE  # it was None
written = oxedi.write(result.tables, envelope, spec=oxedi.TablesAuto.FROM_TABLES)
```

An envelope's `application_sender` and `application_receiver` read back as
`GroupAuto.FROM_INTERCHANGE` when not given, where they read `None`.

## The spec format: `usage` and `elements`

In a spec or a patch, an element's `required` key is refused, true or false: write
`"usage": "required"`, or drop `"required": false` (`situational` is the default). An
occurrence's `codes` map moves under `elements`, one entry per position.

```text
# 0.6
{"segments": {"CLP": {"elements": {"7": {"required": true}}}}}
{"loops": {"2100": {"occurrences": {"patient_name": {"codes": {"8": ["MI"]}}}}}}
```

```python
spec = oxedi.Spec.builtin().patch({
    "segments": {"CLP": {"elements": {"7": {"usage": "required"}}}},
    "loops": {"2100": {"occurrences": {"patient_name": {"elements": {"8": {"codes": ["MI"]}}}}}},
})
```

An occurrence that lists a code its element leaves out is refused. A whole spec still loads with
`Spec.from_json` once those keys are rewritten. A whole spec whose envelope loops state no
`control.fields` writes the sender, receiver, date and time empty: copy the `fields` of
`oxedi/envelope/005010`. Every old key and what to write now is in
[From the old keys to the new](customize/packages.md#from-the-old-keys-to-the-new).

## Smaller breaks

- **The `test` extra is gone.** `pip install "oxedi[test]"` no longer resolves; contributors run
  `make venv`.
- **pyx12 4.1 or later.** `oxedi[pyx12]` requires it, and until pyx12's JSON output carries them,
  errors inside the envelope segments (ISA, GS, ST, SE, GE, IEA) are not reported. See
  [Validating with pyx12](python/pyx12.md).
- **The compat spec.** `oxedi._core.EDI_835_PARSER_PATCH` is removed; load the edi-835-parser spec
  with `oxedi.edi_835_parser.spec()`.
- **No `UnwrittenValue` finding.** The writer writes every column where the reader reads it, so a
  write finding never has that kind.
- **DuckDB extension 0.3.** `COPY`'s `release` option escapes the values that hold a delimiter
  instead of reporting them, and refuses a `release` that is a letter, a digit, whitespace or
  equal to another delimiter.

The edi-835-parser spec, as the compat layer loads it:

```python
import oxedi.edi_835_parser

compat = oxedi.edi_835_parser.spec()
print(compat.tables())
```
