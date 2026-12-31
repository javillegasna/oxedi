# Changelog

All notable changes to oxedi (named oxedi835 up to 0.2.1) are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses semantic
versioning; while the version is `0.x`, a minor release may break the API.

This file covers the Python package; the DuckDB extension has its own changelog in
[`crates/oxedi_duckdb/CHANGELOG.md`](crates/oxedi_duckdb/CHANGELOG.md).

## [Unreleased]

### Added

- `Spec.builtin(guide="X222A1")` picks a built-in spec by its guide, the last part of its `GS08`
  code, next to `version` and `transaction`. Without `version`, the guide's own version is used; a
  guide the set and version do not have is a `ValueError` that names the ones they have.
- `VersionAuto.FIRST` and `GuideAuto.FIRST` name the defaults of `Spec.builtin`: the first built-in
  of the set. `Spec.builtin()` still gives the 835 at 5010.

- Eleven guides are built in, generated from pyx12's maps. At 5010: the 277 `X214`, the 820 `X218` and
  the 999 `X231A1` and `X231`. At 4010: the 270 and 271 `X092A1`, the 276 and 277 `X093A1`, the 277
  `X070`, the 820 `X061A1` and the 834 `X095A1`. `TransactionSet` has a member for each set, such as
  `T999`. `oxedi.parse` and the other readers choose them from `GS08`, and from `ST01` where two sets
  share the code, where such a file was refused. Their tables are the automatic ones, so read them
  with `tables=oxedi.TableSet.ALL`. The 820s' amounts are not balanced and the 4010 guides
  have no `parties` table.

- The 837I of 5010, `X223A2`, is built in, generated from pyx12's map.
  `Spec.builtin(transaction=TransactionSet.T837)` still gives the 837P; the 837I is chosen from `GS08`
  or with `guide="X223A2"`. Its tables are the automatic ones.

- The 834 of 5010, `X220A1`, is built in, generated from pyx12's map. With no version the 834 is now
  this one; `Version.V4010` or `guide="X095A1"` gives the 4010 one. Its tables are the automatic ones.

- The three 837s of 4010 are built in, generated from pyx12's maps: `X098A1` (professional), `X097A1`
  (dental) and `X096A1` (institutional). `Spec.builtin(Version.V4010, TransactionSet.T837)` gives
  `X098A1`. Their tables are the automatic ones, and like the other 4010 guides they have no
  `parties` table.

- The `file` table of `read_table` has a last column, `guide`: the guide of the built-in the file is
  read with, such as `X221A1`.
- The viewer names the file's guide to the engine, so a 4010 file of a set that also has a 5010
  guide shows its tables.
- The viewer's SQL view offers examples for a file of any built-in guide, made from the tables that
  hold rows in it: the rows of the largest, a table joined to the one above it through its reference
  column, and an element that repeats, one row per repetition. The examples of the 835 and the 837P
  stay, each offered when the file has the columns it reads.
- The viewer's SQL view lists each table of the file with its rows, and those with none under one
  line. A list or struct cell of a result is as wide as its text, up to 160 characters, a text its
  column cuts is whole in the cell's title, and a struct type shows as `STRUCT`. A column of times
  of day, such as `GS05`, is read, where it was not shown.
- A transaction-set package's id may end in a guide, as `oxedi/transaction-set/005010/837/X223A2`: the
  set of one guide whose loops differ from the set its other guides share.
- A spec's element takes `max_repetitions`, the most times it may repeat in one segment. Package
  format 9 holds it: a package that writes the key declares `"format": 9`.
- An element that may repeat reads as a list column with one item per repetition: a list of values,
  or of records for a composite. More repetitions than the spec allows are the new diagnostic
  `RepetitionsOverMax`. In the built-ins, `CTX01` of the 999s is one, a repeated context that reads
  as its records, and so is `DMG05` of the 5010 guides.
- `oxedi.write` takes list columns and joins their items with the interchange's repetition
  separator.

### Changed

- **Breaking**: the `elements` table has a `repetition` column, between `element` and `component`,
  null for an element that may not repeat.
- The 837P's automatic tables `2000B` and `2000C` have one more column each, a list of records:
  `subscriber_demographic_information_dmg05` and `patient_demographic_information_dmg05`. Every 5010
  guide shares the 5010 dictionary, and the 834 gives `DMG` its fifth element, which repeats.
- A `CUR` of a 4010 820 is checked against the segment's syntax rules, which the 4010 837 maps state
  and the 4010 dictionary now holds.
- The first read of a process compiles only the built-in spec it uses, not every one, so it starts
  sooner.

## [0.8.1] - 2026-12-27

### Fixed

- The viewer's SQL editor keeps what is typed in it: on the docs site, `s`, `f` or `/` moved the
  focus to the site's search, and `p`, `n`, `,` or `.` went to another page.

## [0.8.0] - 2026-12-26

oxedi now reads and writes a second transaction set, the 837P. This release also breaks the
Python API in a few places; each break is marked **Breaking** below, and
[Migrating to 0.8](https://javillegas.dev/oxedi/latest/migrating-to-0.8/) shows it before and
after.

### Added
- The 837 professional claim (837P, `005010X222A1`) is a built-in, generated from pyx12's 837P map
  and a supplement of three recorded entries. A file whose GS08 declares it is read into the 837P's
  own loops, with its diagnostics, by `oxedi.parse`, `parse_file`, `parse_document`, `stream` and
  `read_table`, where it was read as an 835 before. Its spec declares no table of its own: its data
  is in the automatic tables (below), `2300` (the claims) is its default table, and `result.tables`
  holds only `edges` unless the reading asks for every table. `ST03` is required with the guide's
  id, `005010X222A1`: a file without it, or with another, reads with a diagnostic.
- `Spec.builtin(version, transaction)` takes the transaction set as an `oxedi.TransactionSet`
  (`T835`, the default, or `T837`; `TransactionSet.all()` lists them), so
  `Spec.builtin(transaction=oxedi.TransactionSet.T837)` gives the 837P spec to patch, to ask its
  classification or to build a mask's column lists. A version no built-in of the set covers raises
  `ValueError`, which names a set other than the 835 (`unknown version "4010" of transaction
  "837"`). `Spec.builtin_packages()` returns twelve texts, the 837P's three last.
- Every spec has automatic tables, which hold every element of the file, derived when first asked
  for: one for each loop that repeats, with the loops that appear at most once flattened into its
  columns, and one for each segment that repeats inside a loop. A table is named after its loop
  (`2300`) or its loop and segment (`2300_ambulance_certification`), a column after its segment's
  place and its element (`claim_information_clm01`), and each refers to every table above it by
  that table's name. `oxedi.parse`, `parse_file` and `stream` fill them with
  `tables=oxedi.TableSet.ALL`; `Spec.tables` and `Spec.schema` list them with
  `which=oxedi.TableSet.ALL`, and a spec that cannot derive them raises `SpecError` with the reason.
  Reading a table a parse did not fill is a `KeyError` that says to parse with `TableSet.ALL`.
- `oxedi.write` writes a file from its automatic tables, so an 837P can be written, and a written
  835 keeps the segments no declared table reads. The table names say which set is written;
  declared and automatic tables together are refused, naming one of each. The tables `interchange`
  (one row), `group` and `transaction` must be given, their `ISA`, `GS` and `ST` values come from
  the `Envelope`, and `parties` and `party_ids` are ignored. In an 837P each claim goes under the
  patient or the subscriber it refers to. A null `HL01`, `HL02` or `HL04` is filled with the level's
  number, the id of the level above it and whether levels sit under it; a given one is written as
  given, and an `HL01` or `HL02` that does not fit is refused with what to write.
- The `edges` table: every spec lists it after its declared tables, with one row per loop instance
  and the instance it sits in (`child_loop`, `child_ordinal`, `parent_loop`, `parent_ordinal` and
  `kind`, today always `nesting`). Ordinals count each loop name from 1 across the file, and an
  interchange, which sits in nothing, has no row. `edges` is reserved as a table name and as a `ref`.
- `oxedi.write` takes an `edges` table with the declared or the automatic ones. A table anchored on
  a loop may then leave its reference columns empty, and each row takes its parents from the edges;
  where both are given they must agree. A table anchored on a segment (`adjustments`,
  `provider_adjustments`) keeps its reference columns: an adjustment with an empty `service` is a
  claim-level adjustment, as before. An `edges` table with a missing column, an unknown loop or
  kind, an empty cell, an ordinal below 1, a parent the spec does not allow, an instance with two
  parents, an edge naming a parent row the tables do not hold, or an edge that contradicts a row's
  reference column is refused. The checks run in that order (the cells, the rows named, the
  reference columns), and the first that fails names its first faulty row. An edge whose child row
  is not given is left out, so rows can be dropped with the edges kept whole.
- The tables `parties` and `party_ids`, for the 835 and the 837P, read by name with
  `oxedi.read_table` or with `TableSet.ALL`. `parties` has one row per party with its loop, its
  ordinal, its function, the loop it belongs to, its entity code and role, name, first name, id
  qualifier, id kind and id. `party_ids` has one row per id a party carries in its own segment and
  one per `REF` of the loop the party opens whose qualifier is a known id kind. Under a mask, a
  party's name and ids are hidden unless its entity code and its id qualifier are known not to be
  the patient's; a code that is not known is hidden.
- `oxedi.read_table(data, table_name)` reads one table alone and builds no other, with the names,
  columns and rows of `read_x12(table_name := …)` in DuckDB: a table of the spec, automatic ones
  included, or `file`, `segments` and `elements`, the tables about the file itself, which a file of
  any transaction set gives. `segment_range=oxedi.SegmentRange(first, count)` builds the `segments`
  and `elements` rows of chosen segments only, and `mask=` masks as `parse` does.
- `Mask.with_columns(spec, show=(), hide=())` returns a mask that also shows and hides the columns
  it names (`table.column`): a shown column reads as without a mask, a hidden one is masked by its
  type, and its values are masked in the diagnostics too. A name with no dot, a table or column the
  spec does not have, a column of `parties`, `party_ids` or `edges` and a name in both lists raise
  `ValueError`; a column that holds structure is accepted and changes nothing. A hide reaches every
  column that reads the same element; a list applies by table and column name, so read with another
  spec it applies to that spec's column of the same name. The result of `parse`, a `stream`, the
  tables and each table say in `shown` which masked columns were shown on purpose.
- `Spec.classification(which)` gives, as a table, what a mask does with each column of the tables of
  `which` (the declared tables by default, `TableSet.ALL` adds the automatic tables, `parties` and
  `party_ids`): its type, whether it is `clear`, `masked` (as a `name`, `id`, `date` or `empty`) or
  decided `by_row`, and who decided: the `package`, the party `block`, the `structure`, `nobody` or
  the `row_codes`. A column of a spec can be written `"phi": "clear"`: it says the column holds no
  patient data, so a mask shows it.
- Reading checks the syntax rules between the elements of a segment (such as `P0304`: elements 3
  and 4 go together). The 835 declares those of BPR, REF, DTM, N1, N4, PER, CAS, NM1, QTY, LQ, PLB
  and CUR; the 4010 edition drops the rules of `N4` and `NM1` that name an element it removes. A
  broken rule is a SNIP 2 `SyntaxRuleBroken` diagnostic, one per rule. Writing reads the file back,
  so a row that breaks a rule is a finding on the column of the element at fault, also when its cell
  is null.
- Reading checks the hierarchical levels (`HL`) of an 837P with two SNIP 2 diagnostics:
  `HierarchyIdOutOfSequence` for an id out of sequence and `HierarchyParentMismatch` for a parent
  pointer that disagrees with the nesting of the file.
- In a spec (the package format goes from 3 to 8, and packages of a lower format load as before):
  - `segments.<id>.syntax` declares syntax rules in the five X12 kinds (format 4).
  - A loop's trigger can list several codes at one element (`"where": {"1": ["DN", "P3"]}`): any of
    them opens the loop. A spec whose sibling loops select, at one element of the same segment,
    codes that overlap without being equal is refused, naming the shared code (format 5).
  - A loop's `parent` can list several loops (`"parent": ["2000B", "2000C"]`): the loop, with every
    loop under it, sits under each of them. Reading opens it under the innermost open parent that
    holds it, also when it opens implicitly, and numbers its instances across every parent
    (`2300#3` is the third `2300` of the file, whichever parent holds it). `Spec.loops()` lists it
    once, and a table on it, balancing rules and batches read every copy. A declared table on such a
    loop, or on a loop inside it, or with a column that reads it under several parents at once, is
    read but not written: writing refuses it with the loop and its parents, and says that the
    automatic tables write it. A spec whose parent lists would compile to more than 4,096 loops, or
    whose copies weigh more than 65,536 (one per copy, plus one per occurrence, element entry and
    code each copy lists), is refused (format 5).
  - `under` gives such a loop its own `usage` and `max` under one of its parents
    (`"under": {"2000C": {"usage": "required"}}`); the plain keys apply under every other parent. A
    key that is not one of the loop's parents, `under` on a loop with one parent and a `max` of 0
    are refused (format 5).
  - `segments.<id>.hierarchy` says which element is a hierarchical level's id, which its parent
    pointer (format 6) and which its child code, `child_code` (format 8).
  - `blocks`, in a layer of the same name, says where a concept sits in each segment, what its codes
    mean and which of them name the patient, and an occurrence's `block` names the one it is an
    instance of (format 7). The package `oxedi/blocks/005010` ships the block `party`, over NM1 and
    N1, which `parties`, `party_ids` and the mask read. A block whose forms or ids name a segment,
    an element or a component the spec does not define is refused at load.
  - `default_table` may name an automatic table.
  - A table anchored on loops of several names has a `loop` column with each row's loop name, since
    ordinals count each name apart. `loop` is reserved as a column name and as a `ref`, and a table
    under such a table is refused at load: its reference column could not tell the rows apart.
- The documentation's page [Try it in your browser](https://javillegas.dev/oxedi/latest/start/viewer/)
  holds a new viewer: an 835 or an 837P opens in the Loops, Diagnostics, Text and SQL views, read by
  DuckDB-WASM with the oxedi extension in the browser, with patient data masked until you switch the
  mask off. The transaction set is taken from the file, and the SQL view offers examples for each.

### Changed
- **Breaking:** summaries are removed. `Result.summary(name)` is gone, and a spec that declares
  `summaries` fails to load with an error that names the key. Read the table instead: the rows of
  `claims` (`claims.height` in Polars), `claims["patient_id"].drop_nulls().n_unique()` for the
  patients, `payments["total_payment_amount"].sum()` for the payments (a `Decimal`), and the
  `payer_*` and `payee_*` columns of `payments`. `oxedi.edi_835_parser` keeps `count_claims()`,
  `count_patients()`, `sum_payments()`, `payer` and `payee`.
- **Breaking:** a table's `row` is the 1-based ordinal of its loop instance in the file (a table on a
  segment numbers its rows from 1), and the reference columns (`payment`, `claim`, `service`) hold that
  `row` of the row above; both counted from 0 before. Joins of a reference to the parent's `row` work
  as before. Code that selects a row by its number (`pl.col("row") == 0`) adds 1; code that uses `row`
  or a reference as a position in the table looks the row up by its `row` value instead. A table
  written without its `row` column numbers its rows from 1, as reading does, and the rows below it
  refer to them that way. Findings and errors name a position in a table as `row index N` and a
  value of the column as `"row" N`.
- **Breaking:** `Spec.builtin` takes an `oxedi.Version` only, as its signature says: a version
  given as text, such as `Spec.builtin("4010")`, raises `TypeError`
  (`Spec.builtin(version='4010'): version must be an oxedi.Version, not str`). Pass
  `oxedi.Version.V4010`.
- **Breaking:** `oxedi.Delimiters()` has the repetition separator `^`, so it equals
  `oxedi.Envelope.DEFAULT_DELIMITERS`: delimiters given by hand have one default for reading and
  writing, the one the DuckDB extension's `delimiters` option has. `repetition=None` is still no
  repetition separator; pass it for a file that has none and holds `^` in its data.
- **Breaking:** a custom spec with a table named `diagnostics`, `file`, `segments`, `elements` or
  `*`, or a repeating (or top-level) loop with one of those names, is refused at load: they are names
  a binding gives a meaning of its own. So is one whose loop is named `row`, `loop`, `segment` or
  `edges` and repeats (or is a top-level loop): the automatic table of that loop and its reference
  column would take the name of an automatic column or of the `edges` table. The refusal says which
  name it clashes with; rename the table or the loop.
- **Breaking:** Rust (the core crate is not published): the `summary` module, `Summary`,
  `Spec::summaries`, `Spec::summary`, the `Summary*Model` types and `SummaryDefError`,
  `Segment::write_to` and `SegmentWriteError`, `element::split_raw`, `read_tree`, `read_tree_with`,
  `LoopTree::owner`, `Problem::record` and `ProblemRecord` are removed, and `oxedi_core::api` no
  longer exports the types no binding uses (`LoopTree`, `LoopDef`, `Tokenizer`, `Control` and
  others), which stay public at their own modules.
- A file of another transaction set or guide than the spec reads is refused instead of read as an
  835, when both of its marks disagree with the spec: its first GS08 is none of the versions the
  spec declares, and its `ST01` (any element of the transaction header the spec gives codes) holds a
  code outside the spec's. Then `oxedi.parse`, `parse_file` and `stream` (before its first batch)
  raise `ParseError` naming the segment, the code, the spec's codes and versions. So an 837 read with
  the 835's spec, or an 837 whose GS08 no built-in declares, is refused. A wrong `ST01` under the
  spec's own GS08 is read with a diagnostic, as before, and a spec that declares no version or gives
  the header no codes refuses nothing. `oxedi.parse_document` does not check.
- Under a mask the 835 tables hide eleven more columns, because they may identify a person: `payments`
  `trace_number`, `payee_id`, `payee_address`, `payee_city`, `payer_technical_contact_name`,
  `payer_technical_contact_number`, `payment_date`, `production_date`; `claims`
  `rendering_provider_id`; `provider_adjustments` `provider_id`, `fiscal_period_date`. The other 48
  columns are declared clear. The `edi_835_parser` tables, which hid none, now hide the columns that
  can hold patient data: names, ids, addresses and cities, and dates.
- Under a mask a column with no `phi` is hidden by its type: text becomes an `id` token, a date
  follows the date mode, and a number or a time is null; before it was shown as read. A segment index
  and an envelope control number or count still show as read, and a column that reads a party takes
  what the party block says: its entity code and id qualifier show, its name and first name show when
  the spec fixes its role to one that is not the patient (a provider, a payer, the submitter, the
  receiver) and are a name token otherwise, and its id is a token. The automatic tables follow the
  same rule. A spec of your own that relies on the old default must write `"phi": "clear"` on the
  columns it shows; a `phi` it writes is kept. The built-in specs and the `edi_835_parser` spec
  classify every column they declare. A validation says a spec can be masked when one of its columns
  is not clear.
- Under a mask a diagnostic's datum is written as read only where the spec declares its place clear in
  every occurrence of the segment; anywhere else, and in a diagnostic that names no element or a
  balance diagnostic, it is a token or a reduced date. With a spec that flags no column, such as the
  837P's, every datum is a token. A rule's text still states the amounts, control numbers and segment
  ids it compares. This holds for `mask=` of `oxedi.parse`, `parse_file` and `stream`,
  `Mask.diagnostics` and `oxedi.pyx12.validate`.
- The built-in 5010 835 dictionary, transaction set and guide are generated from pyx12's 835 map
  and a supplement that holds, each with its reason, what the map does not (element names, scales,
  REF04, the version element, balancing and the PLB05 to PLB13 reason codes). `CUR04` to `CUR21`
  and the unused `TS3` positions are now checked when a file carries them. An element the guide
  requires at one place is now required there: `PER03`/`PER04` of the payer's web site and the claim
  contact, `N103`/`N104` of the payee, `NM108`/`NM109` of the insured, service provider, crossover
  carrier and corrected priority payer names, and `NM103` of the last two. A file that lacks one gets
  a new diagnostic.
- The built-in 4010 composes over these packages, so a 4010 file gets the same requirements, but for
  the two `PER` places and the `TS3` positions, which stay as the 4010 defines them. A 4010 claim's
  patient name now needs its last and first name (`NM103` and `NM104` of `NM1*QC`), as the 4010 guide
  states: a file that lacks one gets a diagnostic, and writing refuses an empty one.
- The built-in 005010 dictionary is generated from the 835 and 837P maps together, so every 5010
  spec built on it, the 835 included, also defines the 837P's segments.
- The 835 and 837P transaction sets build on `oxedi/blocks/005010`: a list of package files for the
  built-in 5010 stack must include `blocks/005010.json`.
- A spec of your own that maps one side of a syntax rule without the other, or none of a required
  rule's elements (a rule whose elements have no column and no code to write), is now refused for
  writing, with a remedy that says which columns to add or remove.
- A table whose anchor loops sit under different tables (a loop under several parents with tables on
  every level) now loads instead of being refused: it has a reference column for every table above
  any of its anchors, empty on the rows that do not sit under that table.
- `oxedi.validate_stack` reports `can write` for a stack that declares no table, such as the 835
  guide's or the 837P's: a write reads its automatic tables. It reported `the stack has no tables`
  before; a stack with declared tables reports as before.
- The wheel's native module holds the built-in package texts once instead of twice.

### Removed
- The earlier browser viewer, the page served at `/viewer/` beside the documentation: the viewer is
  now the one on [Try it in your browser](https://javillegas.dev/oxedi/latest/start/viewer/).

### Fixed
- A mask with `DateMode.SHIFT` no longer keeps a patient's dates as written: a patient whose shift
  was 0 days now moves by 183, so masked output with `SHIFT` changes for those patients only.

## [0.7.0] - 2026-12-04

This release breaks the Python API in a few places and changes the format of a custom spec once;
each break is marked **Breaking** below, and
[Migrating to 0.7](https://javillegas.dev/oxedi/latest/migrating-to-0.7/) shows it before and
after.

### Added
- Specs are stacks of layer packages. A package is a JSON file
  `{"package": {"format", "id", "layers", "bases"}, "spec": {...}}`; the built-in 835 is five 5010
  packages (envelope, dictionary, transaction set, implementation guide, views) and the 4010 is
  three editions over them. `Spec.from_packages(top, pool)` loads a stack, `Spec.builtin_packages()`
  returns the shipped package texts, and `oxedi.validate_stack(top, pool)` answers `Valid` (what
  the stack can read, write and mask, with the reasons it cannot, and the `changes` its editions and
  patches make) or `Invalid` with the error that names the package, the key and the value. A
  package that narrows its bases may not loosen what they allow. The package format is 3 and
  stable: a reader takes formats 1 to 3 and refuses a higher one naming both numbers. See
  [Packages and layers](https://javillegas.dev/oxedi/latest/customize/packages/).
- Conformance kits: `oxedi.run_kit(manifest, stack, files)` runs a kit (a JSON manifest naming
  each case's X12 input and its expected tables and diagnostics) on a `Valid` stack and reports
  each case as `KitPassed`, `KitDiffers` (with the first difference) or `KitBroken`;
  `oxedi.kit_files(manifest)` lists the files it names.
- Summaries: a spec declares `summaries` (named `count`, `distinct`, `sum` and `row` figures over
  its tables) and a `default_table`, and `Result.summary(name)` reads any of them as an `int`, a
  `Decimal`, a dict of a row's fields or `None`. The built-in 835 declares `count_claims`,
  `count_patients`, `sum_payments`, `payer` and `payee`, and `claims` as its default table. A
  summary error starts `Result.summary("<name>"): `.
- Typed defaults instead of `None`: `oxedi.SpecAuto.FROM_FILE`, `oxedi.DelimitersAuto.FROM_HEADER`,
  `oxedi.ByAuto.INNERMOST_ENVELOPE` (`transaction` for the 835), `oxedi.GroupAuto.FROM_INTERCHANGE`
  and `oxedi.TablesAuto.FROM_TABLES`, the defaults of `spec`, `delimiters`, `stream`'s `by`, an
  envelope's group application codes and `write`'s `spec`; each parameter takes its own class, so
  a member of another one is a type error. `Envelope.DEFAULT_DELIMITERS`, `DEFAULT_QUALIFIER`,
  `DEFAULT_USAGE_INDICATOR` and `DEFAULT_CONTROL_NUMBER` hold the envelope's defaults (runtime
  introspection shows them as `...`).
- `oxedi.DateMode` (`YEAR`, `SHIFT`, `KEEP`) for `Mask`'s `dates`.
- `oxedi.Version` (`V5010`, `V4010`, with `text` and `str()`), the X12 release of a built-in spec,
  and `Spec.DEFAULT_VERSION`. `Spec.builtin` takes a `Version` (the text, such as `"4010"`, is
  still accepted); an unknown one reads `Spec.builtin(version="6020"): unknown version "6020";
  version must be one of "5010", "4010"`.
- Spec introspection: `Spec.tables()`; `Spec.column_source(table, column)` → `ElementSource`
  (`segment`, `element`, `component`), where a column reads its value; `Spec.element_sources(table)`
  and `Spec.group_sources(table)` (`GroupSource`: `first`, `step`, `offset`, `component`,
  `holds(position)`); `Spec.trigger_segment(name)`, the segment that opens a loop; and
  `Spec.envelope()`, the envelope loops outermost first as `oxedi.EnvelopeLoop` (`name`,
  `trigger`, `end`, `opener_element`, `closer_element`, `count_element`).
- `Segment.element(position, component=None)` and `Segment.has(position, component=None)` read an
  element or one of its components by 1-based position.
- For adapters to external validators: `Diagnostic.external(origin, message, level, ...)`,
  `Mask.diagnostics(diagnostics, document, spec, own_text=())`, `Document.loop_paths(spec,
  segments)` and `oxedi.parse_document(data)` → `(document, spec, leading)`.
- `oxedi.JsonValue` and `oxedi.JsonObject`, the types `Spec.patch` takes.
- In a spec: an occurrence's element entry (`elements.<pos>`) may set `codes`, `usage` (`required`
  only tightens), `min` and `max`, applied in that occurrence only, and a missing element or a
  length out of range then names the occurrence (`… in occurrence "patient"`); a `version` may
  leave out `values` to cover the codes of the element it names; an envelope loop states
  `control.fields`, which element holds the sender, receiver, date, time, usage indicator and
  group application codes.
- With a release character in the envelope's delimiters, the writer escapes a value holding the
  element or component separator, the segment terminator or the release character instead of
  reporting it (the repetition separator and the interchange header's values stay findings); the
  file reads back with the same release character given to the reader.
- A guide to packages, [Packages and layers](https://javillegas.dev/oxedi/latest/customize/packages/),
  with a table from the old spec keys to the new ones.

### Changed
- **Breaking:** the spec format changes once. In a spec or a patch, an element's `required` key
  is refused (write `"usage": "required"`, or drop `"required": false`), and an occurrence's
  `"codes": {"1": ["PR"]}` is now `"elements": {"1": {"codes": ["PR"]}}`. An occurrence that lists
  a code its element's `codes` leave out is refused. A whole spec still loads with
  `Spec.from_json`. Every old form and what to write now:
  [From the old keys to the new](docs/customize/packages.md#from-the-old-keys-to-the-new).
- **Breaking:** `Result.count_claims()`, `count_patients()`, `sum_payments()`, `payer` and `payee`
  are removed; use `Result.summary("count_claims")` and so on.
- **Breaking:** `oxedi.Mask`'s `dates` is an `oxedi.DateMode` (`DateMode.YEAR`, the default,
  `SHIFT` or `KEEP`) instead of the text `"year"`, `"shift"` or `"keep"`; a text raises
  `TypeError`.
- **Breaking:** typed defaults replace `None`. `parse`, `parse_file`, `stream` and
  `oxedi.pyx12.validate` default `spec` to `SpecAuto.FROM_FILE`, and the first three `delimiters`
  to `DelimitersAuto.FROM_HEADER`; `Envelope`'s `application_sender` and `application_receiver`
  default to `GroupAuto.FROM_INTERCHANGE` and read back as it (they read `None`), its `delimiters`
  to `Envelope.DEFAULT_DELIMITERS`, and `write`'s `spec` to `TablesAuto.FROM_TABLES`. Passing
  `None` to any of these raises `TypeError`. `stream`'s `by` defaults to
  `ByAuto.INNERMOST_ENVELOPE` (it was `"transaction"`), checked against the spec the file chooses
  with `SpecAuto.FROM_FILE`; `WriteError`'s `findings` defaults to `()`.
- **Breaking:** a spec patch that removes a table or column a summary reads must also remove the
  summary (`null`); otherwise `Spec.patch` raises `SpecError` naming the summary.
- **Breaking:** a whole spec or envelope package whose envelope loops state no `control.fields`
  writes the sender, receiver, date and time elements empty, and the read-back reports each
  required one; add the `fields` of `oxedi/envelope/005010`. The built-in specs write the same
  bytes.
- **Breaking:** `oxedi[pyx12]` requires pyx12 4.1 or later, and `oxedi.pyx12.validate` reads
  pyx12's JSON error output: until it carries them, errors inside the envelope segments (ISA, GS,
  ST, SE, GE, IEA) are not reported. A finding's `rule` ends with pyx12's own name for the error,
  an interchange, group or transaction finding is placed at the control element of the spec in
  use, and the validation is faster.
- **Breaking:** the `test` extra is gone (`pip install "oxedi[test]"` no longer resolves);
  contributors install the test tools with `make venv`.
- **Breaking:** `oxedi._core.EDI_835_PARSER_PATCH` is removed; `oxedi.edi_835_parser.spec()` loads
  the compat spec, now a patch package with a conformance kit that ships as the data of
  `oxedi.edi_835_parser`.
- `Spec.patch` takes `str | JsonObject` instead of `dict[str, Any]`, and a value JSON cannot hold
  (a set, bytes, a non-str key, NaN, an integer beyond 64 bits) raises `TypeError` naming its
  place, instead of json's message or a silent conversion.
- `Spec.to_json()` returns canonical JSON for every spec, loaded, patched or built in: no key
  equal to its default, no `null`, keys in name order; `Spec.patch` merges over it.
- The writer takes an envelope element's default code and widths from the spec's rule for that
  element, so a guide or patch that narrows the ISA, GS or ST header is written as narrowed; places
  a column in the occurrence the reader reads it from (a column whose `where` code its element's
  list leaves out is written and reported by the read-back, and one that fits several occurrences
  is refused as `AmbiguousSource`); and refuses a spec whose envelope loop has no occurrence its
  trigger opens on, where it wrote a file without that header. With the 4010 spec it writes the
  payer technical contact (`PER*BL` in loop 1000A), which reads back with a `ReadBack` finding.
- A fault in a spec is reported by the model read at its path from the root (`.` for the root),
  before any compile fault, the first in key order:
  ``spec: at segments.CLP.elements.3: unknown field `lenght`, expected one of ...``,
  `spec: at loops.2100.occurrences.clp.usage: "usage" must be "required" or "situational"; found "x"`,
  `spec: at tables.claims.columns.patient_id.phi: "phi" must be "name", "id" or "date"; found "ssn"`,
  `spec: at summaries.s: holds 2 operations (count, sum); ...`. A key holding `.`, `/`, `#` or
  whitespace is quoted in the path.
- Clearer errors: `Delimiters` names a value that is not one byte as `delimiter element must be
  exactly one byte, got 2 bytes: "**"`; an unknown table, in `Tables[name]` (`KeyError`),
  `oxedi.write` and `Spec.column_source`, reads `table "x" is not a table of the spec; its tables
  are "a", "b"`; a float column written for a decimal one names the decimal type and says to give
  `decimal.Decimal` values; `Document.loop_paths` names an index past the end; an envelope date
  that is not a calendar date reads `date 10000-01-01 is not a calendar date`, and a time out of
  range adds the range; a missing repetition separator names the interchange version; `phi` on
  an envelope control element speaks of diagnostics about envelope controls.
- The browser viewer's WebAssembly module is 230 KB gzipped, down from 253 KB, and its
  Diagnostics tab says "No diagnostics" when a file, or a level, has none.

### Removed
- **Breaking:** the write finding kind `UnwrittenValue`: the writer writes every column where the
  reader reads it, so no column is left unwritten.

### Fixed
- The writer and the reader agree on the repetition separator of a custom spec: at interchange
  version 00402 or later the writer writes the envelope's repetition separator in ISA11, and below
  it the element's code. A spec that lists codes for ISA11 at such a version is reported by the
  read-back (code not in list), so `write()` refuses it.
- A spec whose table has a column for the whole element of a segment and another for a component of
  the same element is refused with the column that already writes it, where the second column's
  value used to be dropped without a finding.
- A column that writes the whole of a composite element no longer leaves the writer refusing the
  element's required components, and no longer adds a single-code component beside it, where that
  value was dropped when the segment was written.

## [0.6.0] - 2026-10-18

### Added
- `oxedi.Mask(key, dates="year")` and the `mask=` argument of `parse`, `parse_file` and `stream`:
  the columns the spec flags as patient data (names and ids as keyed 16-character tokens, dates
  reduced to the year, shifted or kept) are masked in the tables and in the diagnostics that
  quote them. The spec marks them with the new `phi` and `phi_seed` keys. The built-in spec
  flags the patient's name and id, the claim number, the payer control number, the group number,
  the statement and service dates, the line item control number and
  `provider_adjustments.reference_id`; a `PLB` reference that equals a claim number gets the same
  token as `claims.claim_id`. The raw document is never masked. A key under 16 bytes raises
  `ValueError`. A spec that flags a column reading an envelope control number or count (`ST02`,
  `SE01`, `GS06`, ...) is refused.
- `oxedi.pyx12.validate` accepts `mask=` and `spec=`. With `mask=`, a finding about a place a
  column flagged as patient data reads has its value masked as `parse` masks its diagnostics, in
  its datum and in pyx12's message, and the flagged values of its segment that the message quotes
  are masked too; pyx12 still reads the original file. Values of 4 or more characters are replaced
  wherever the message quotes them, shorter ones only where they stand apart. A finding for an
  exception inside pyx12 keeps the exception's type and leaves out its text. `spec=` locates the
  findings' loops and sets the columns masked, so a patched spec masks here what it flags in
  `parse`. The exact rules are in [Sharing data without patient
  information](https://javillegas.dev/oxedi/latest/python/without-patient-data/).
- A viewer in the browser at <https://javillegas.dev/oxedi/viewer/>: drop an 835 file to see its
  summary, tables, diagnostics, text and loops. The parser runs as WebAssembly in the page, and
  the page cannot open network connections. A "Hide patient data" switch masks the patient data
  the spec flags.
- `Spec.schema()`: the schema of every table of a spec (built-in or patched) without a file, as a
  mapping of table name to `pyarrow.Schema` with the Arrow types `parse` gives each table. The
  field metadata of a reference column (`payment`, `claim`, `service`) names the table it points
  at under `oxedi.parent`. It needs pyarrow.
- A documentation site at <https://javillegas.dev/oxedi/> (versioned, with a Python API
  reference, recipes and every example run in CI); the README is now its front page. The
  documentation is organized for readers: a five-minute tutorial, a primer on the 835, a
  reference of every table and column, a glossary, and short guides by task. Old page addresses
  redirect to the new ones.

### Changed
- A spec patch that removes or unflags `claims.patient_id` now needs `"phi_seed"` cleared
  (`"phi_seed": null`) or pointed at another `id` column in the same patch; otherwise it raises
  `SpecError`, with or without a mask.

### Fixed
- The documentation now describes how interest balances: a claim's interest is reported in
  `AMT*I` and paid through `PLB` with reason code `L6`, so a claim that carries interest balances
  under the existing rules.

## [0.5.0] - 2026-10-12

### Added
- `Result.spec` and `Tables.spec`: the spec that projected the tables, the one given to `parse` or
  `stream`, or the built-in selected from the file's version. `oxedi.write(frames, envelope,
  spec=result.spec)` writes your own frames with the spec of the file they came from.

### Fixed
- `oxedi.pyx12.validate` reports every error pyx12's engine records, read from its error tree
  instead of its JSON report: element errors of the envelope segments (`ST`, `SE`, `GS`, `GE`,
  `ISA`, `IEA`) and segment errors pyx12 cannot attach to an envelope node are no longer lost.
  It no longer changes logging state (`logging.disable`, levels, propagation) while it runs. On
  first use it attaches a `logging.NullHandler` to the `pyx12` logger when that logger has no
  handler, so pyx12's records are not printed by default and reach the handlers you configure;
  this also applies to code that runs pyx12 directly in the same process.
- `oxedi.pyx12.validate` places a count or control number that does not match on the trailer
  segment, at its element, with the value as `datum`; a duplicate control number on the header
  at its element. A file pyx12 rejects points at its `ISA` segment with the `ISA` bytes as
  `datum`, and a failure after the last segment names the last segment pyx12 completed.
- `oxedi.pyx12.validate` fills `path` with the loops open at the finding's segment, as `parse`
  names them, and `datum` with the element's bytes, or the segment id for a finding with no
  element, when pyx12 gives no value.
- Writing a decimal that cannot be rescaled up to the column's scale (a negative scale, for
  example) reports that it overflows the scale instead of claiming it has too many decimals, and
  a zero decimal is accepted when it only needs scaling up.

### Changed
- `oxedi.write` no longer writes the transaction set header's implementation convention reference
  (`ST03`): no table column or envelope field carries it, the 5010 835 map pyx12 validates
  against marks it Not Used, and the writer does not invent envelope data. A written 5010 header
  is now `ST*835*0001~`.
- `Segment.raw` and `Segment.id` read from the segment's span without parsing its elements.
- Package metadata on PyPI: a description that names the 835 and the writer, keywords, the
  healthcare-industry, libraries and typed classifiers, and Homepage and Documentation links.
- Documentation reorganized into a shorter README and guides under `docs/`, with a
  `CONTRIBUTING.md` for development.

## [0.5.0rc1] - 2026-10-12

Release candidate of 0.5.0, published to TestPyPI only. Same code as 0.5.0.

## [0.4.0] - 2026-10-06

### Added
- `oxedi.write(tables, envelope, spec=None, allow_findings=False)` writes an 835 from tables:
  the tables of a parse, or a mapping of Arrow, Polars or pandas tables with the spec's columns.
  The spec's projection is inverted (each column becomes its element, a single-code qualifier is
  written on its own), rows nest by their `payment`, `claim` and `service` columns, and the file
  is read back with the spec. 5010 and 4010, by the spec that parsed the tables or the one given.
  Only what the tables hold is written; `Document.write()` still reproduces a file byte for byte.
- `oxedi.Envelope`: the sender and receiver with their qualifiers, date and time, usage indicator,
  first control number, optional group application codes, delimiters and line breaks. The writer
  derives the fixed-width `ISA`, matching control numbers and the counts.
- Strict writing: any finding (a required value missing, a code or length out of range, a broken
  or out-of-order row reference, a value holding a delimiter, a balancing rule that fails) raises
  `oxedi.WriteError` (a `ValueError`) listing every finding, and nothing is written. Its
  `findings` are `oxedi.WriteFinding`s, each naming the table, row and column (or the envelope
  field), its kind and the diagnostic behind it. `allow_findings=True` returns `(bytes,
  findings)` instead. Totals are checked, never computed; the claim rule does not model interest
  (`AMT*I`). A null text cell in the middle of a segment is written as an empty element and reads
  back as `""`.
- Six level-2 (SNIP 2) diagnostics from the loop structure, raised while reading:
  `RequiredOccurrenceMissing` (a loop instance closed without a required occurrence),
  `OccurrenceOverMax` (an occurrence repeats past its maximum in one instance), `LoopOverMax`
  (a loop has more instances than its maximum under one parent), `OutOfOrder` (a segment comes
  after one with a higher position), `UnknownOccurrence` (a segment the loop holds matches none
  of its occurrences, e.g. an unknown qualifier) and `RequiredLoopMissing` (a required child
  loop is absent). Each names the loop and its path, the occurrence and the segment; the
  segment stays in the document.
- Code lists per occurrence: an element is checked against the list of the occurrence its
  segment takes (e.g. the seven NM1 of loop 2100, told apart by NM101); the element's own list
  still applies to a segment that matches no occurrence. `CodeNotInList` names the occurrence
  whose list it used.
- A table column can name an occurrence instead of `segment` + `where`
  (`{"occurrence": "patient_name", "element": 3}`), read a loop above the table's anchor
  (`{"loop": "2100", "occurrence": "claim_payment_information", "element": 1}` in a services
  table gives each service its claim's id), and choose among repeated matches with `pick`:
  `"first"` (the default), `"last"` or a 1-based position. A loop above the anchor offers the
  segments its enclosing instance read before the row's instance opened. Invalid sources are
  rejected when the spec loads, naming the table, the column and the value. Existing `segment`
  + `where` columns work as before; several built-in columns now name occurrences, with
  identical cells.

- Balancing rules in the spec, a new `balancing` section: in every instance of a loop, signed
  amounts (elements of occurrences in that loop or below it) must add up exactly. The built-in
  5010 and 4010 specs declare the guide's three: `service_balance` (SVC02 − SVC03 = the service's
  CAS amounts), `claim_balance` (CLP03 − CLP04 = the CAS amounts of the claim and its services)
  and `transaction_balance` (BPR02 = Σ CLP04 − Σ PLB amounts). Each failure is a new level-3
  (SNIP 3) diagnostic, `BalanceMismatch`, naming the rule, the loop instance, the expected and
  computed amounts and the segments read. An absent optional amount counts as zero; an instance
  with a missing required amount or a value that is not a decimal is left to those findings.

- New columns in the built-in tables, so the tables hold what a valid file needs: `payments`
  gains `payer_technical_contact_name`, `payer_technical_contact_qualifier` and
  `payer_technical_contact_number` (the payer's PER*BL contact, null on 4010 files),
  `payer_id_qualifier` and `payee_id_qualifier` (N103); `claims` gains `header_number` (LX01 of
  the claim's header loop), `patient_id_qualifier` and `rendering_provider_id_qualifier` (NM108)
  and `rendering_provider_entity_type` (NM102). Existing columns and their values are unchanged.

### Changed
- A custom patch that deletes a loop or an occurrence a balancing rule reads, or retypes one of
  its amounts away from `R`, must also remove that rule (`"balancing": {"claim_balance": null}`);
  otherwise the spec fails to load with an error that names the rule and the key.
- In text columns, an element (or component) the segment does not have is `null` and one it
  has but leaves empty is `""`; both used to be `null`. Number and date columns keep `null` for
  both. The `oxedi.edi_835_parser` layer keeps the library's values.
- A spec loop now declares its segments as `occurrences`, an object keyed by occurrence name:
  each occurrence names its `segment`, its position `pos`, and optionally its `usage`
  (`required` or `situational`), its maximum repeat `max`, a `qualifier` (the element and
  codes that tell it apart from other occurrences of the same segment) and code lists of its
  own (`codes`). A loop may also declare its maximum repeat `max` and its `usage`. The
  occurrence the loop opens on must have the lowest `pos`. The `segments` list of a
  loop is removed: a patch of your own that redefines a loop's `segments` must move to
  `occurrences`, where it can add, change or remove one occurrence by name.

## [0.4.0rc1] - 2026-10-06

Release candidate of 0.4.0, published to TestPyPI only. Same code as 0.4.0.

## [0.3.0] - 2026-10-05

The project is renamed to `oxedi`; the code is the same as 0.2.1 apart from the name.

### Changed
- The package is now `oxedi` (`pip install oxedi`, `import oxedi`, native module
  `oxedi._core`) and the version line continues at 0.3.0. The extras keep their names
  (`oxedi[pyx12]`, `oxedi[edi-835-parser]`, `oxedi[polars]`, `oxedi[pandas]`) and the API is
  otherwise unchanged.
- `Diagnostic.origin` for the parser's own findings is now `"oxedi"` (was `"oxedi835"`), also
  in the DuckDB extension's diagnostics.
- The `oxedi835` project on PyPI is retired; releases 0.1.0 to 0.2.1 stay under that name.

## [0.2.1] - 2026-10-04

Type stubs, stricter PLB checks and small fixes.

### Added
- Type stubs for the whole native API and a `py.typed` marker, so type checkers (mypy,
  pyright) and IDEs see every signature, parameter name, return type and attribute. The stub
  is generated from the binding and checked against the runtime in CI.

### Changed
- The 5010 spec checks the provider adjustment reason code in every PLB adjustment composite
  (PLB05-1 to PLB13-1), not only the first.
- `CodeNotInList` messages list the allowed codes when there are five or fewer.
- A spec that lists a version value twice is rejected when it loads.
- `oxedi835.pyx12.validate` ignores `pyx12`'s user and system configuration files.
- `validate` given a file opened in text mode raises a `TypeError` that names binary mode.
- The internal external-diagnostic constructor raises a `ValueError` naming the argument
  for an integer out of range.
- `help()` and `inspect.signature` show the real defaults of `Delimiters(...)`
  (`element=b'*'`, `component=b':'`, `segment=b'~'`) instead of `...`.
- For Rust users of the core: `Rule::CodeNotInList.codes` is the list of codes (it was a
  count); `VersionError` gains `DuplicateValue` and is now `#[non_exhaustive]`.

### Fixed
- Wheels and sdists no longer contain `__pycache__` directories or `.pyc` files.

## [0.2.0] - 2026-10-04

Spec versions, code lists and validation with pyx12.

### Added
- A built-in spec for each 835 version: 5010 (`005010X221A1`, the default) and 4010
  (`004010X091A1`), available as `Spec.builtin(version="5010" | "4010")`. Each spec declares
  the version it covers as data, in a new optional `version` section.
- Code lists in the spec format: an element or component may list its allowed values in
  `codes`. A spec is checked when it loads: an empty list, a duplicate code, a code outside
  the element's length, or codes on a numeric element are rejected with errors that name the
  key path and the value. The built-in specs carry the code lists from the HIPAA maps that
  `pyx12` ships; external code sets (claim adjustment and remark codes, states, currencies)
  are left out.
- A new level-2 diagnostic, `CodeNotInList`, for a value outside its element's code list.
- `oxedi835.pyx12.validate(source)`, behind the extra `pip install "oxedi835[pyx12]"`:
  validates a file with `pyx12` and returns `oxedi835.Diagnostic`s, so its findings mix with
  those from `parse`. Envelope errors and `pyx12` failures are level 1, segment and element
  errors level 2. An exception inside `pyx12` becomes a finding instead of a traceback.
  Nothing is written to disk.
- `Diagnostic.origin` (`"oxedi835"`, or `"pyx12"` for findings from `validate`) and
  `Diagnostic.code` (the external validator's own code).
- `Segment.span`: the segment's byte range in the input, `(start, end)`. Use
  `document[d.segment].span` to find the bytes a diagnostic points at.
- A `Changelog` link on the PyPI page.

### Changed
- `parse`, `parse_file` and `stream` called without `spec=` now pick the built-in spec that
  matches the version the file declares (GS08), and fall back to 5010. An explicit `spec=` is
  used as given.
- The 5010 spec is stricter, completed from `pyx12`'s 5010 map: 12 elements are now required
  (among them BPR16, TRN03, CLP06, CLP07 and SVC03), the interchange loop accepts TA1, and 42
  elements have code lists. 5010 files may show new diagnostics, each naming the element and
  the value. 4010 files are checked against the 4010 spec, which follows `pyx12`'s 4010 map.
- For Rust users of the core: `Rule` is now `#[non_exhaustive]` and gains the variants
  `CodeNotInList` and `External`.

## [0.2.0rc1] - 2026-10-04

Release candidate of 0.2.0, published to TestPyPI only. Same code as 0.2.0.

## [0.1.0] - 2026-10-04

First usable version of oxedi835.

### Added
- Lossless parsing of EDI 835 files: every input byte lands in exactly one segment, so
  `write()` gives the file back unchanged, including files with a UTF-8 byte order mark.
- Typed tables (`payments`, `claims`, `services`, and the others the built-in spec defines)
  that reach Polars, pyarrow, pandas and DuckDB through the Arrow PyCapsule interface without
  copying.
- Diagnostics returned as values instead of exceptions, each naming the rule, the position
  and the offending datum.
- Streaming with `oxedi835.stream`, one transaction (or any loop) at a time, with memory
  bounded by that loop; the GIL is released while parsing.
- Data-driven spec: `Spec.builtin().patch({...})` extends segments and table columns with
  JSON Merge Patch documents.
- `oxedi835.edi_835_parser`, a compatibility layer for `edi-835-parser` 1.8.0 that returns the
  same frames cell for cell (`pip install "oxedi835[edi-835-parser]"`).
- One `abi3` wheel per platform for Python 3.11 and later: Linux x86_64 and aarch64
  (manylinux 2.28), Linux x86_64 (musllinux 1.2), macOS x86_64 and arm64, and Windows x86_64;
  plus the source distribution.
- A README and PyPI page covering installation, usage and local development, and a guide for migrating from `edi-835-parser` (`docs/migrating-from-edi-835-parser.md`).

## [0.1.0rc1] - 2026-10-04

Release candidate of 0.1.0, published to TestPyPI only. Same code as 0.1.0.

[Unreleased]: https://github.com/javillegasna/oxedi/compare/v0.8.1...HEAD
[0.8.1]: https://github.com/javillegasna/oxedi/releases/tag/v0.8.1
[0.8.0]: https://github.com/javillegasna/oxedi/releases/tag/v0.8.0
[0.7.0]: https://github.com/javillegasna/oxedi/releases/tag/v0.7.0
[0.6.0]: https://github.com/javillegasna/oxedi/releases/tag/v0.6.0
[0.5.0]: https://github.com/javillegasna/oxedi/releases/tag/v0.5.0
[0.5.0rc1]: https://github.com/javillegasna/oxedi/releases/tag/v0.5.0rc1
[0.4.0]: https://github.com/javillegasna/oxedi/releases/tag/v0.4.0
[0.4.0rc1]: https://github.com/javillegasna/oxedi/releases/tag/v0.4.0rc1
[0.3.0]: https://github.com/javillegasna/oxedi/releases/tag/v0.3.0
[0.2.1]: https://github.com/javillegasna/oxedi835/releases/tag/v0.2.1
[0.2.0]: https://github.com/javillegasna/oxedi835/releases/tag/v0.2.0
[0.2.0rc1]: https://github.com/javillegasna/oxedi835/releases/tag/v0.2.0rc1
[0.1.0]: https://github.com/javillegasna/oxedi835/releases/tag/v0.1.0
[0.1.0rc1]: https://github.com/javillegasna/oxedi835/releases/tag/v0.1.0rc1
