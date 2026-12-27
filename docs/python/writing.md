# Writing 835 files

`oxedi.write` turns tables into an 835 file. The tables can come from a parse, or be your own
Arrow, Polars or pandas tables with the spec's columns. It also writes an 837P from its automatic
tables: see [Write an 837P](#write-an-837p).

To reproduce a parsed file byte for byte, you do not need the writer: use
`result.document.write()` (see [Reading](reading.md#get-the-file-back-byte-for-byte)).

## Parse, change and write a file

This example changes the trace number of the example file and writes a new file:

```python
import datetime
import polars as pl
import oxedi

result = oxedi.parse_file("remittance.835")
frames = result.tables.to_polars()   # {table name: polars frame}
frames["payments"] = frames["payments"].with_columns(trace_number=pl.lit("CHK100235"))

envelope = oxedi.Envelope(
    sender_id="ACMEPAYER",
    receiver_id="SUNRISECLINIC",
    date=datetime.date(2024, 1, 10),
    time=datetime.time(9, 0),
    usage_indicator="T",  # "P" (production) is the default
    line_break=True,
)
data = oxedi.write(frames, envelope, spec=result.spec)  # bytes, one interchange
print("\n".join(data.decode().splitlines()[:5]))  # the first five segments
```

```text
ISA*00*          *00*          *ZZ*ACMEPAYER      *ZZ*SUNRISECLINIC  *240110*0900*^*00501*000000001*0*T*:~
GS*HP*ACMEPAYER*SUNRISECLINIC*20240110*0900*1*X*005010X221A1~
ST*835*0001~
BPR*I*690*C*CHK************20240112~
TRN*1*CHK100235*1512345678~
```

- `write` returns the file as bytes. Save it with `Path("out.835").write_bytes(data)`.
- The writer is strict. If the money does not balance or the file would not read back clean,
  it raises `oxedi.WriteError` and writes nothing. See
  [When the writer refuses a file](when-write-refuses.md).

## Pass the right spec

The writer uses the spec that parsed the tables, else the built-in 5010 spec.

- A dictionary of frames, as above, does not carry the parse's spec. Pass it:
  `spec=result.spec` (`result.tables.spec` is the same one).
- For a 4010 file you can also pass `oxedi.Spec.builtin(oxedi.Version.V4010)`.

!!! warning "4010 files"
    Without the 4010 spec, a 4010 file is written as 5010 and refused.

## Know what is written

- A table you leave out has no rows. A column you leave out is null.
- Rows nest by their `payment`, `claim` and `service` columns, the `row` (from 1) of their parent.
- `result.tables` also holds `edges`. Written with the other tables, it fills an empty reference
  column of `claims` and `services` (`adjustments` keep theirs as given) and is checked against
  the filled ones. Leave it out to write by the reference columns
  alone, for example after you change a reference or renumber a parent row. See
  [Writing from your own tables](own-tables.md#let-the-edges-fill-the-references).
- The table names say what is written: the declared tables, or the automatic ones that
  `tables=oxedi.TableSet.ALL` reads, never both. Of the automatic ones, `interchange` (one row),
  `group` and `transaction` must be given; the envelope still gives their `ISA`, `GS` and `ST`
  values. `parties` and `party_ids` are ignored.
- Only what the tables hold is written. Segments no column reads are left out, for example the
  payer's `PER*CX` or the bank details of `BPR`.

??? note "Details: the transaction header"
    An 835's transaction set header carries no implementation convention reference, so a written
    5010 header is `ST*835*0001~`. An 837P's does: `ST*837*0001*005010X222A1~`.

<a id="envelope"></a>

## Write lists

A [list column](reading.md#elements-that-repeat) writes its items as the repetitions of the
element, joined with the interchange's repetition separator. Null and an empty list write nothing;
an empty item keeps its place (`A^^B`). The fields of a record go by name, and one that is missing
writes an empty component. An item that holds the separator is a finding, and so is a list of
several items when the interchange has no separator, as in 4010.

## Fill in the envelope

`oxedi.Envelope` gives what the tables cannot:

- `sender_id` and `receiver_id`, with their qualifiers `sender_qualifier` and
  `receiver_qualifier` (default `"ZZ"`).
- `date` and `time`.
- `usage_indicator` (`"P"` by default).
- `control_number`, the first one (default 1).
- `application_sender` and `application_receiver`, for the group header (default
  `oxedi.GroupAuto.FROM_INTERCHANGE`: the interchange id, trailing spaces trimmed).
- `delimiters`, default `oxedi.Envelope.DEFAULT_DELIMITERS`.
- `line_break`: a line break after each segment.

A value holding a delimiter is reported, unless the delimiters give a release character
(`oxedi.Delimiters(release=b"?")`). Then a value holding the element separator, the component
separator, the segment terminator or the release character is written with the release
character before it, for example `A?*B`, and gives no finding. The values of the interchange
header and a value holding the repetition separator are still reported. A file written this
way reads back only when the reader is given the same release character:
`oxedi.parse(data, delimiters=...)`.

The writer works out the rest:

- The fixed-width `ISA`.
- The control numbers that must match: `ISA13`/`IEA02`, `GS06`/`GE02`, `ST02`/`SE02`.
- The counts: `SE01`, `GE01`, `IEA01`.
- Where each envelope value goes: each envelope loop's `control.fields` in the spec
  ([The envelope package](../customize/packages.md#the-envelope-package)).
- Every other envelope element: the first code its rule allows, padded to its fixed width (numbers with leading zeros)
  (for example ISA14 `0`).

## Write an 837P

The 837P declares no tables of its own, so it is written from the automatic ones. Read every table,
change what you need and write them all back:

```python
result = oxedi.parse_file("claims.837", tables=oxedi.TableSet.ALL)
frames = result.tables.to_polars()
frames["2300"] = frames["2300"].with_columns(
    claim_information_clm01=pl.concat_str(pl.lit("NEW-"), pl.col("row"))
)

data = oxedi.write(frames, envelope, spec=result.spec)
segments = data.decode().splitlines()
print("\n".join(segments[2:4]))
print([segment.split("*")[1] for segment in segments if segment.startswith("CLM")])
```

```text
ST*837*0001*005010X222A1~
BHT*0019*00*BATCH0904*20240301*1200*CH~
['NEW-1', 'NEW-2']
```

A claim goes under the patient its `2000C` names, or under the subscriber its `2000B` names when
`2000C` is empty. When it names both, the patient must sit under that subscriber.

A null `HL01`, `HL02` or `HL04` is filled: the level's number in the transaction, the id of the level
above it, and `1` or `0` for whether levels sit under it. A given one is written as given, and an
`HL01` or `HL02` that does not fit is refused with what to write. So after adding or deleting
levels, empty the three columns and the writer numbers them again:

```python
for table in ("2000A", "2000B", "2000C"):
    numbers = [name for name in frames[table].columns if name.endswith(("_hl01", "_hl02", "_hl04"))]
    empty = pl.lit(None, dtype=pl.String)
    frames[table] = frames[table].with_columns(empty.alias(name) for name in numbers)

data = oxedi.write(frames, envelope, spec=result.spec)
print([segment for segment in data.decode().splitlines() if segment.startswith("HL")])
```

```text
['HL*1**20*1~', 'HL*2*1*22*0~', 'HL*3**20*1~', 'HL*4*3*22*0~']
```

What the writer does not do for an 837P:

- It does not fill in the envelope tables. Give `interchange` (one row), `group` and `transaction`
  as a reading does.
- `COPY` in DuckDB does not write it.

## Write from SQL

The DuckDB extension writes the same file from SQL with `COPY`. For the same tables and
envelope, the bytes equal those of `oxedi.write`. See [Writing with COPY](../duckdb/writing.md).

## Next

- [Writing from your own tables](own-tables.md){ #from-your-own-tables }: number your rows the way the writer expects.
- [When the writer refuses a file](when-write-refuses.md){ #findings }: findings, money and empty text.
