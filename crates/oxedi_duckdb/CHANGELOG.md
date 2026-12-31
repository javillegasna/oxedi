# Changelog

All notable changes to the oxedi DuckDB extension are documented here. This file covers the
extension only; the Python package's changes are in [`CHANGELOG.md`](../../CHANGELOG.md) at the
repository root. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)
and the extension has its own version.

## [Unreleased]

### Added

- `read_x12` with no `table_name` reads the `transaction` table, one row for each transaction
  (`ST`), for a built-in set or a stack of `packages` that declares no default table and no table of
  its own: `read_x12('received.999', transaction := '999')`. It was an error that listed the tables.
  The 835 still gives `claims` and the 837P `2300`. A stack that declares tables of its own and no
  `default_table` keeps the error, which now also says that none of its tables is its transactions'.

- `guide := 'X222A1'` in `read_x12`, `read_835` and `oxedi_schema`, and `guide 'X221A1'` in `COPY`:
  the built-in spec by its guide, the last part of its `GS08` code, next to `transaction` and
  `version`. Without `version`, the guide's own version is used; a guide the set and version do not
  have is an error that names the ones they have, and it cannot be given with `packages`.

- `transaction` takes seven more sets, whose eleven guides are generated from pyx12's maps. At 5010:
  the 277 `X214`, the 820 `X218` and the 999 `X231A1` and `X231`. At 4010: the 270 and 271 `X092A1`,
  the 276 and 277 `X093A1`, the 277 `X070`, the 820 `X061A1` and the 834 `X095A1`. Their tables are
  the automatic ones. The 820s' amounts are not
  balanced and the 4010 guides have no `parties` table.

- The 837I of 5010, `X223A2`. `transaction := '837'` still gives the 837P; the 837I is chosen from
  `GS08` or with `guide := 'X223A2'`. Its tables are the automatic ones.

- The 834 of 5010, `X220A1`. `transaction := '834'` with no version is now this one;
  `version := '4010'` or `guide := 'X095A1'` gives the 4010 one. Its tables are the automatic ones.

- The three 837s of 4010: `X098A1` (professional), `X097A1` (dental) and `X096A1` (institutional).
  `transaction := '837', version := '4010'` gives `X098A1`. Their tables are the automatic ones and
  they have no `parties` table.

- `table_name := 'file'` has a last column, `guide`: the guide of the built-in each file is read with,
  such as `X221A1`.
- An element that may repeat (`max_repetitions` in its spec) reads as a `LIST` column, of `STRUCT`
  for a composite, and `oxedi_schema` gives its type. In the built-ins, `CTX01` of the 999s is
  one, a repeated context that reads as its records, and so is `DMG05` of the 5010 guides.
- `COPY` takes those `LIST` columns and joins their items with the interchange's repetition
  separator.

### Changed

- The 837P's automatic tables `2000B` and `2000C` have one more column each, a `LIST` of `STRUCT`:
  `subscriber_demographic_information_dmg05` and `patient_demographic_information_dmg05`. Every 5010
  guide shares the 5010 dictionary, and the 834 gives `DMG` its fifth element, which repeats.
- A `CUR` of a 4010 820 is checked against the segment's syntax rules, which the 4010 837 maps state
  and the 4010 dictionary now holds.
- The extension for DuckDB-WASM is built as one codegen unit, which makes the file a browser downloads
  smaller. The native builds are unchanged.
- The error for a file whose table has other columns than the query was bound with names both guides
  and says to pass `guide`, which picks the version too.
- `LOAD oxedi` compiles no built-in spec and describes no table: each spec is compiled and described
  the first time a call uses it.
- **Breaking**: the `elements` table has a `repetition` column, between `element` and `component`,
  NULL for an element that may not repeat.

## [0.4.1] - 2026-12-27

### Fixed

- The community build for DuckDB-WASM (`wasm_eh`): DuckDB's CI runs `make wasm_eh`, a target the
  repository did not have, so 0.4.0 is not published for that platform.

## [0.4.0] - 2026-12-26

The extension reads a second transaction set, the 837P, and its function is now named `read_x12`;
`read_835` stays. Two changes are marked **Breaking** below, and
[Migrating to 0.8](https://javillegas.dev/oxedi/latest/migrating-to-0.8/#sql-the-duckdb-extension-04)
says what to change in a query.

### Added
- `read_x12` is the table function's name and `x12` the `COPY` format's (`FORMAT x12`), since the
  core reads more than one transaction set. `read_835` and `FORMAT edi835` stay as the same
  function and format under their earlier names, with the same parameters and result, and an error
  names the one the statement used.
- `read_x12(…, transaction := '837')` reads an 837P (`005010X222A1`) into the automatic tables of
  its spec: `2300`, its claims and the default table, `2400`, its service lines, `parties`,
  `party_ids`, `edges` and one per other loop or segment that repeats; `table_name := '*'`,
  `version`, `mask_key` and the reserved tables work as for an 835.
  `oxedi_schema(transaction := '837')` describes them. Without the parameter, or with NULL, the 835
  is read as before. An unknown set or version is refused naming the ones there are, and `packages`
  refuses `transaction` as it refuses `version`. `COPY` does not write an 837P.
- `read_x12(…, mask_key := …, mask_show := ['claims.patient_last_name'], mask_hide :=
  ['claims.charge_amount'])` chooses columns a mask shows and hides, each `table.column` of a
  declared or automatic table of the spec, as `Mask.with_columns` does in Python and with the same
  rows. A name the spec refuses fails the bind with the core's reason, either list without
  `mask_key` is an error, and NULL or a NULL column is refused.
- `read_x12(…, table_name := 'edges')` reads one row per loop instance with the instance it sits
  in, each named by its loop and its 1-based ordinal among the instances of that loop name in the
  file.
- `read_x12(…, table_name := 'file')` reads one row per file with the spec version and transaction
  set it was read with, its number of segments and bytes, and its delimiters (the repetition one is
  NULL when the file has none).
- `read_x12(…, table_name := 'segments')` reads one row per piece of the file with its index,
  identifier, byte range, original bytes and the loop instance that holds it; with a mask the `raw`
  column is left out.
- `read_x12(…, table_name := 'elements')` reads one row per piece of each segment's text, as the
  core splits it: the segment identifier, each element and each component of a composite, with its
  byte range in the file, its value and the name the spec gives the place; with a mask the `start`,
  `end` and `value` columns are left out.
- `read_x12(…, segment_range := {'first': 24, 'count': 1})` builds only the rows of the chosen
  segments of the `segments` and `elements` tables, the rows a `WHERE` on `segment` gives, without
  building the rest of the file's; a range past the file's last segment stops there, and any other
  table refuses the parameter.
- `read_x12(…, table_name := '*')` reads one row per file whose one column, `tables`, is a STRUCT
  of every table of the spec as a list of rows: the input `COPY … (FORMAT x12)` takes.
- `oxedi_schema` lists the `edges`, `file`, `segments` and `elements` tables too.
- `COPY … (FORMAT x12)` takes an `edges` field with the tables. A table anchored on a loop may then
  leave its reference columns empty, and each row takes its parents from the edges; where both are
  given they must agree. A table anchored on a segment (`adjustments`, `provider_adjustments`)
  keeps its reference columns: an adjustment with an empty `service` is a claim-level adjustment,
  as before. An `edges` field with a missing column, an unknown loop or kind, an empty cell, an
  ordinal below 1, a parent the spec does not allow, an instance with two parents, an edge naming a
  parent row the tables do not hold, or an edge that contradicts a row's reference column is
  refused. The checks run in that order (the cells, the rows named, the reference columns), and the
  first that fails names its first faulty row. An edge whose child row is not given is left out.
- A table anchored on loops of several names, in a spec from `packages`, has a `loop` column after
  `row` with each row's loop name, since ordinals count each name apart.
- Built for `windows_amd64_mingw` (DuckDB in R on Windows, MSYS2), on Rust's GNU target, and for
  DuckDB-WASM (`wasm_eh`); the community descriptor no longer excludes them. In DuckDB-WASM,
  `read_x12` refuses a path with a glob pattern, saying that patterns are not expanded there and to
  list the files.

### Changed
- **Breaking:** a table's `row` is the 1-based ordinal of its loop instance in the file (a table on a
  segment numbers its rows from 1), and the reference columns (`payment`, `claim`, `service`) hold
  that `row` of the row above; both counted from 0 before. Joins of a reference to the parent's
  `row` work as before. A query that selects a row by its number (`WHERE "row" = 0`) adds 1; one
  that uses `row` or a reference as a position looks the row up by its `row` value instead; for
  `COPY ... (FORMAT x12)`, the rows below a table given without its `row` column refer to its rows
  from 1. Errors name a position in a table as `row index N` and a value of the column as `"row" N`.
- **Breaking:** a spec with a table (or a repeating loop) named `diagnostics`, `file`, `segments`,
  `elements` or `*` is refused when it loads: the extension gives those names a meaning of its own.
- The `diagnostics` row of a file that is not an X12 interchange (`ignore_errors := true`) has
  `origin` `read_x12`, and its `rule` starts with `read_x12:`, whichever name the query called.
  A filter on `origin = 'read_835'` now matches nothing.
- A file of another transaction set or guide than the one read is refused, such as an 837 without
  `transaction := '837'`, where it was read as an 835 before: a file whose first GS08 is none of the
  versions of the spec it is checked against, and whose `ST01` holds a code outside that spec's, is
  an error naming the file, the segment, the code, the codes and the versions, for the `diagnostics`
  table too, so it fails the query, also with `ignore_errors := true`. Without `version :=`, a file
  is checked against the built-in of the set its first GS08 chooses (a 4010 file against the 4010),
  else against the set's default; with `version :=` or `packages :=`, against the spec named or
  given. A wrong `ST01` under that spec's own GS08 is read with a diagnostic, as before.
- With `mask_key`, eleven more columns of the 835 tables are hidden, because they may identify a
  person (the list is in the [Python changelog](../../CHANGELOG.md)); the other 48 are declared
  clear. The masking rules for a spec from `packages` and for the values the `diagnostics` table
  quotes change as they do there: a column with no `phi` is hidden by its type, a value is quoted
  only at a place the spec declares clear, and a spec that flags no column masks every one.
- The `diagnostics` table reports a broken syntax rule of the 835 (a pair, a required one, an
  exclusion, a conditional or a list conditional of elements of a segment) as a SNIP 2 row.
- A `packages` list for the built-in 5010 stack must include `blocks/005010.json`.
- A table in a spec from `packages` whose anchor loops sit under different tables (a loop under
  several parents with tables on every level) now loads instead of being refused: it has a
  reference column for every table above any of its anchors, empty on the rows that do not sit
  under that table.

### Fixed
- `read_x12(…, mask_dates := 'shift')` no longer keeps a patient's dates as written: a patient
  whose shift was 0 days now moves by 183, so masked output with `shift` changes for those
  patients only.

## [0.3.2] - 2026-12-04

### Fixed
- The SQL tests pass on Windows, so DuckDB's community repository can build the extension for
  `windows_amd64`: one test pinned DuckDB's text for a missing file, which on Windows names the
  absolute path. The extension itself is unchanged.

## [0.3.1] - 2026-12-04

### Fixed
- The extension builds on Windows again: `make` stopped there before any target with
  `ModuleNotFoundError: No module named 'fcntl'`, so DuckDB's community repository could not build
  0.3.0 for `windows_amd64`. The extension itself is unchanged.

## [0.3.0] - 2026-12-04

### Added
- `read_835(..., delimiters := {'release': '?'})` reads every file with the delimiters given, the
  struct `COPY … (FORMAT edi835, delimiters {...})` takes, instead of the ISA's, so a file written
  with a release character reads back.
- `packages`: `read_835(..., packages := [...])` reads, `COPY … (FORMAT edi835, packages [...])`
  writes and `oxedi_schema(packages := ['envelope.json', …, 'top.json'])` describes the tables of a
  stack of package files you give (the last file is the top, the others its bases), read with
  DuckDB's file system and checked as `oxedi.validate_stack` does; it cannot be given with
  `version`, and `COPY`'s unknown-option message lists it.
- `read_835(..., mask_key := ..., mask_dates := 'year' | 'shift' | 'keep')` hides patient data:
  the columns the spec flags are replaced by keyed 16-character tokens or coarser dates, and the
  diagnostics are masked the same way. A NULL or short key is refused, and `mask_dates` without
  `mask_key` is an error.
- The table function `oxedi_schema(version := '5010', binary := false)`: every table `read_835`
  returns (`diagnostics` included), one row per column with `table_name`, `column_name`,
  `column_type` (the type `DESCRIBE` gives for `read_835` with the same `version` and `binary`),
  `parent` (the table a reference column points at, else NULL) and `position`, without a file.

### Changed
- A field left out of `COPY`'s `delimiters` keeps the envelope's default, the repetition
  separator `^` included, as when `delimiters` is not given (it used to drop the repetition
  separator, which a 5010 interchange refuses); `'repetition': NULL` writes without one.
- `COPY` names the interchange version when it is refused for a missing repetition separator:
  `the interchange version "00501" (ISA12) carries a repetition separator in ISA11, but the
  envelope field "delimiters.repetition" is not set; set it to the separator to write`.
- The error for a table macro parameter given with `:=` or `=>` says that this DuckDB version
  does not substitute it, since newer versions (2.0.1) do and the macro then works.
- **Breaking:** `COPY`'s `release` option now makes values holding the element separator, the component
  separator, the segment terminator or the release character be written escaped with it, instead of
  reported (the repetition separator stays a finding); the interchange header's values are the
  exception and stay findings. `COPY` now refuses a `release` that is a letter, a digit, whitespace
  or equal to another delimiter.
- `COPY` checks the `date` and `time` options with the core, for a typed value and for text
  alike: text such as `'25:00'` or `'2024-02-30'`, of the right form but not a time or a day,
  used to be reported as having the wrong form. A time with a fraction is `the option "time" is
  TIME 10:30:00.5: time 10:30:00.5 has a fraction of a second; the envelope holds whole seconds`,
  a time out of range is `... is TIME 24:00:00: time 24:00:00 is out of range; it must be from
  00:00:00 to 23:59:59`, and a day the calendar lacks is `... is VARCHAR "2024-02-30": date
  2024-02-30 is not a calendar date`.
- `COPY` with a delimiter that is not one byte says `delimiter element must be exactly one byte,
  got 2 bytes: "**"` (it was `b'**'`).
- `COPY` with a DOUBLE or FLOAT field for a decimal column says `table "claims" field
  "charge_amount" is DOUBLE: a float may not hold the spec's decimal128(38, 2) values exactly;
  give decimal values; cast it to DECIMAL`.
- An unknown table reads `table "nope" is not a table of the spec; its tables are ...`, in
  `read_835`'s `table_name` (which adds `table_name may also be "diagnostics"`; it was `unknown
  table "nope"; table_name must be one of ...`) and in `COPY ... (FORMAT edi835)`.
- Without `table_name`, `read_835` returns the table the chosen spec declares as its
  `default_table` (`claims` for the built-in 835, as before).
- `read_835` fills only the table it reads instead of every table of the spec and then keeping
  one, so each scan of one table takes about a fifth less time (900 files, 127 MB, one thread:
  `table_name := 'claims'` from 4.6 s to 3.6 s). The rows are unchanged, and the `diagnostics`
  table is unchanged.

### Fixed
- `COPY ... (FORMAT edi835)` accepts a zero decimal that only scales up and names an
  overflowing scale as an overflow.
- The macro-parameter error of `read_835` and `oxedi_schema` names the parameter only when
  DuckDB's qualified name has a single dot; with more dots the macro's name may contain a dot too,
  so the error says `write table_name = <the parameter>` instead of guessing.
- A table macro that forwards its parameter to `table_name` or `version` with `:=` while the
  path is fixed now fails with an error that says the value must be a constant string and to write
  the argument with `=` (`table_name = tbl`), which forwards the parameter, instead of naming
  DuckDB's internal identifier as an unknown table or version.
- `COPY ... (FORMAT edi835)` names the type of a field it refuses for every DuckDB type
  (`BIT`, `BIGNUM`, `GEOMETRY` and `VARIANT` included), and a type a newer DuckDB added by its
  id (`an unknown DuckDB type (id 42)`), instead of "a type without a primitive name".

## [0.2.0] - 2026-10-12

### Added
- The copy format `edi835`: `COPY (SELECT {'payments': ..., 'claims': ...}) TO 'out.835' (FORMAT
  edi835, sender_id ..., receiver_id ..., date ..., time ...)` writes the tables of the spec
  back into an 835 with the core writer, byte for byte equal to `oxedi.write` with the same
  envelope. Its options are those of `oxedi.Envelope` and `version`. It is strict: any finding
  fails the `COPY` with the listing `oxedi.WriteError` shows and nothing is written. The `time`
  option takes a `TIME`, a `TIME_NS` or text, and a time column takes `TIME` or `TIME_NS` in
  whole seconds.
  The transaction set header is written without its implementation convention reference
  (`ST03`), as `oxedi.write` writes it.

## [0.1.2] - 2026-10-06

### Fixed
- A test compared the file names a glob returns with forward slashes; on Windows the operating
  system writes them with backslashes. The test now normalizes the separators, so the community
  build passes on Windows. 0.1.1 was never published because of it.

## [0.1.1] - 2026-10-06

### Fixed
- The test of a file that cannot be opened no longer pins the operating system's error text, so
  the extension's tests pass on Windows and DuckDB's community build publishes it on every
  platform. 0.1.0 was never published because that test failed on Windows.

### Added
- The diagnostics table carries six new level-2 rules from the loop structure:
  `RequiredOccurrenceMissing`, `OccurrenceOverMax`, `LoopOverMax`, `OutOfOrder`,
  `UnknownOccurrence` and `RequiredLoopMissing`; `CodeNotInList` may check an element against
  the code list of the occurrence its segment takes.
- The diagnostics table carries the level-3 rule `BalanceMismatch`: a balancing rule of the spec
  (service, claim and transaction balancing in the built-in 835) that does not add up.

### Changed
- A text cell whose element is present but empty is now `''`; an absent element stays `NULL`
  (both used to be `NULL`). Numeric and date columns keep `NULL` for both.

## [0.1.0] - 2026-10-05

### Added
- The DuckDB extension `oxedi`, installed with `INSTALL oxedi FROM community; LOAD oxedi;`:
  `read_835(...)` returns the payments, claims, services, adjustments, provider adjustments and
  diagnostics tables in SQL.

[Unreleased]: https://github.com/javillegasna/oxedi/compare/duckdb-v0.4.1...HEAD
[0.4.1]: https://github.com/javillegasna/oxedi/releases/tag/duckdb-v0.4.1
[0.4.0]: https://github.com/javillegasna/oxedi/releases/tag/duckdb-v0.4.0
[0.3.2]: https://github.com/javillegasna/oxedi/releases/tag/duckdb-v0.3.2
[0.3.1]: https://github.com/javillegasna/oxedi/releases/tag/duckdb-v0.3.1
[0.3.0]: https://github.com/javillegasna/oxedi/releases/tag/duckdb-v0.3.0
[0.2.0]: https://github.com/javillegasna/oxedi/releases/tag/duckdb-v0.2.0
[0.1.2]: https://github.com/javillegasna/oxedi/releases/tag/duckdb-v0.1.2
[0.1.1]: https://github.com/javillegasna/oxedi/releases/tag/duckdb-v0.1.1
[0.1.0]: https://github.com/javillegasna/oxedi/releases/tag/duckdb-v0.1.0
