# Customizing the spec

A JSON spec defines the structure of a transaction set and the columns of each table. You can choose a
version, or adapt the spec to a payer's variations with a patch, without touching the code.
`parse`, `parse_file` and `stream` all accept `spec=`.

The built-in specs are stacks of packages, one per layer. To write a package of your own, check it
and run its conformance kit, see [Packages and layers](packages.md).

## Choose a version

By default oxedi reads the version a file declares (`ISA12` and `GS08`) and uses the matching
built-in spec:

- 5010 (`005010X221A1`), the default.
- 4010 (`004010X091A1`), for 4010 files.

Pass `spec=` to override it, or pick one yourself:

```python
from pathlib import Path
import oxedi

data = Path("remittance-4010.835").read_bytes()
spec = oxedi.Spec.builtin(version=oxedi.Version.V4010)
result = oxedi.parse(data, spec=spec)
print(result.spec, len(result.tables["claims"]))
```

```text
Spec(name='835', loops=8, tables=6) 4
```

`guide` picks the built-in by the name of its guide, the last part of its `GS08` code: `X221A1`,
`X091A1` or, with `transaction=oxedi.TransactionSet.T837`, `X222A1`. Without `version`, the guide's
own version is used; a guide the set and version do not have is a `ValueError` that names the ones
they have:

```python
by_guide = oxedi.Spec.builtin(guide="X091A1")
print(by_guide.to_json() == spec.to_json())
```

```text
True
```

`result.spec` is the spec that projected the tables: the one you gave, or the built-in one
selected from the file's version.

## Add a column with a patch

A patch in JSON Merge Patch format (RFC 7386) adapts the spec. This one adds a column to
`claims`, read from `REF02` of the claim's `REF*CE`:

```python
spec = oxedi.Spec.builtin().patch({
    "tables": {"claims": {"columns": {
        "contract_class": {"segment": "REF", "where": {"1": "CE"}, "element": 2}
    }}}
})
result = oxedi.parse(Path("remittance.835").read_bytes(), spec=spec)
print("contract_class" in result.tables["claims"].columns)
```

```text
True
```

- Objects merge key by key.
- Arrays are replaced whole.
- `patch` accepts JSON text or a mapping of JSON values (`oxedi.JsonObject`). It raises
  `oxedi.SpecError` when the result is not a valid spec, and `TypeError`, naming the place, for a
  value JSON cannot hold (a set, bytes, NaN, a key that is not `str`).

## Choose where a column reads

A column reads one element of one segment. You pick the segment in one of two ways:

- `segment`, with optional `where` conditions on its elements:
  `{"segment": "REF", "where": {"1": "CE"}, "element": 2}`.
- A named occurrence of the loop: `{"occurrence": "patient_name", "element": 3}`.

Add `loop` to read a loop inside the table's anchor or above it. In the services table, this
column gives each service its claim's id:

```python
import polars as pl

spec = oxedi.Spec.builtin().patch({
    "tables": {"services": {"columns": {
        "claim_id": {"loop": "2100", "occurrence": "claim_payment_information", "element": 1}
    }}}
})
services = oxedi.parse_file("remittance.835", spec=spec).tables["services"].to_polars()
print(services.select("row", pl.col("claim_id", "procedure_code").cast(pl.String)))
```

```text
┌─────┬──────────┬────────────────┐
│ row ┆ claim_id ┆ procedure_code │
│ --- ┆ ---      ┆ ---            │
│ i64 ┆ str      ┆ str            │
╞═════╪══════════╪════════════════╡
│ 1   ┆ CLM1001  ┆ 99213          │
│ 2   ┆ CLM1001  ┆ 85025          │
│ 3   ┆ CLM1002  ┆ 97110          │
│ 4   ┆ CLM2001  ┆ 99212          │
└─────┴──────────┴────────────────┘
```

`Spec.column_source(table, column)` says which segment, element and component a column reads, as the spec resolved it:

```python
print(spec.column_source("services", "claim_id"))
```

```text
ElementSource(segment=b'CLP', element=1, component=None)
```

??? note "Details: when the segment repeats"
    When an occurrence repeats, `pick` chooses `"first"` (the default), `"last"` or the n-th
    match, counting from 1. It chooses among the segments read while the row's loop instance
    is open. A loop above the anchor offers the segments its enclosing instance read before the
    row's instance opened.

??? note "Details: which segments a segment column reads"
    When the spec loads, oxedi works out the one occurrence of the reading loop that a column's
    `segment` and `where` choose: the occurrence whose qualifier the `where` fixes, or the
    segment's only occurrence when it has no qualifier. The column reads only the segments the
    parser placed in that occurrence that hold the `where` conditions, and the writer writes the
    value there. When no one occurrence fits (the `where` does not fix the qualifier, or fixes it
    to a code no occurrence lists), the column reads every segment of that id that holds the
    conditions. The writer writes such a column only when the `where` leaves the qualifier free
    and the loop has one occurrence of the segment; otherwise it refuses the spec, naming the
    occurrences it could be (none when no occurrence takes the code).

## Classify columns

Which columns [hide patient data](../python/without-patient-data.md) when you pass a mask is
part of the spec. A column carries a `phi` key with one of four words:

- `"clear"` says the column holds no patient data: a mask leaves it as read. It fits any column,
  an envelope control or count element included.
- `"name"` and `"id"` become a keyed token. They need a text column (`AN` or `ID` element, or
  one the spec does not type).
- `"date"` shifts or reduces a date. It needs a date (`DT`) column.

A column with no `phi` that reads a party's `NM1` or `N1` (an occurrence the spec marks
`"block": "party"`) takes what the party block says: its entity code and id qualifier print as
read, its name and first name as read when the spec fixes the party's role to one the block names
as not the patient's, and as a `name` token otherwise; its id is always an `id` token, as the file,
not the spec, says which kind of id it is. The role is fixed by the occurrence's qualifier, by the
column's `where`, or by the trigger of the loop that opens on the occurrence, when the column reads
its first segment and the loop has no child loop or holds no other segment of the trigger's id.
A word you write wins: `"clear"` on the name or the id of any party is kept, a patient's included.

Any other column with no `phi` is hidden under a mask, by its type: text becomes an `id` token,
a date follows the mask's date mode, and a number or a time comes out null. Only a segment index
and an envelope control number or count print as read, as they hold the file's structure. Write
`"clear"` on a column you know holds no patient data. `spec.classification()` lists what a mask
does with each column and who decided it (see
[Sharing data without patient information](../python/without-patient-data.md#ask-a-spec-what-a-mask-hides)).

A table can also carry `phi_seed`, the name of one `id` column. With `dates=oxedi.DateMode.SHIFT`
its value decides how many days the row and the rows under it move; the built-in `claims` table
uses `patient_id`.

```python
spec = oxedi.Spec.builtin().patch({
    "tables": {"claims": {"columns": {
        "contract_class": {"segment": "REF", "where": {"1": "CE"}, "element": 2, "phi": "id"}
    }}}
})
mask = oxedi.Mask("a-secret-of-at-least-16-bytes")
result = oxedi.parse(Path("remittance.835").read_bytes(), spec=spec, mask=mask)
print("contract_class" in spec.schema()["claims"].names)
```

```text
True
```

A patch that flags a numeric column, uses another word, flags a column that is not a date with
`"date"`, names a `phi_seed` column the table lacks, or names one that is not flagged `"id"`
raises `oxedi.SpecError` with the table, the column and the reason. A patch that removes or
unflags `claims.patient_id` must also set `"phi_seed": null` on `claims` (or name another `id`
column).

## Add or change a segment

A loop's segments are named occurrences. A patch adds one by its name, or changes it, or
removes it with `null`:

```json
{"loops": {"1000A": {"occurrences": {"xx": {"segment": "XX", "pos": 11400}}}}}
```

`pos` orders the occurrences of a loop. The occurrence a loop opens on comes first: every other
occurrence of the loop has a higher `pos`.

??? note "Details: how positions are numbered"
    The transaction and every loop below it share one position space. The built-in spec
    numbers a segment of the transaction's n-th table at n × 10000 plus its
    implementation-guide position: 1000A's N1 is 10800, 2100's CLP 20100. A child loop's
    occurrences sit at their own positions inside that space.

## Write with a custom spec

A patched spec also writes: pass it to `oxedi.write(frames, envelope, spec=spec)`. See
[Writing](../python/writing.md). Each column is written where it is read.

## Spec keys reference

Every key a spec can hold, with what it means and the Rust code that reads it. In a package, the
layer that may write each key is in [Who writes which key](packages.md#who-writes-which-key). A spec has two
layers in the core. Loading, in `oxedi_core::spec_load`, reads the whole spec, its top level
included, once as its `SpecModel`, whose parts are the typed `*Model`s (`LoopModel`,
`TableModel`, `SegmentModel`, `BalanceModel`), each declared in
`crates/oxedi_core/src/spec_load/model/`, then checks the model and compiles it into the schema:
the definitions of `oxedi_core::spec`, which reading and writing use. In the Rust column, files
are under `crates/oxedi_core/src/`: a `spec_load/` file compiles and checks the key, a `spec/`
file holds its compiled definition, and any other path is code that uses it. For the internal
names, see the [glossary](https://github.com/javillegasna/oxedi/blob/master/ARCHITECTURE.md#glossary).
A load error names the failing key by its path from the root: an unknown key is an error that
names its path and the keys allowed there, a missing required key one that names its path only,
and a value of the wrong type one that names its path and what it expected, as in
`spec: at version.element: invalid type: string "8", expected usize`. Positions of elements and
components are 1-based. The code names differ from the JSON in three places: a table's
`loops` are its *anchors*, `end` is a loop's *closer*, and `ref` is the *reference* name.

### Root

| Key | Required | Meaning | Rust |
|-----|----------|---------|------|
| `name` | yes | The spec's name, shown in `Spec(name=...)`. A package does not write it: a stack takes it from its top package's id. | `Spec::name`, `spec_load/build.rs` |
| `loops` | yes | The loop structure, by loop name; at least one loop. | `LoopDef`, `spec_load/build.rs`, `spec_load/build_loops.rs` |
| `segments` | no | Names and types the elements of each segment id. | `SegmentDef`, `spec_load/segments.rs` |
| `blocks` | no | The blocks of meaning, by name: where each concept sits in each segment, the extra ids and the codes a block reads. | `BlockModel`, `spec_load/model/blocks.rs` |
| `tables` | no | The tables of the projection, by table name. | `TableDef`, `spec_load/compile.rs` |
| `balancing` | no | Amounts that must add up inside a loop, by rule name. | `BalanceRule`, `spec_load/balance.rs` |
| `version` | no | Which versions of the format the spec covers, used to choose a built-in spec. | `DeclaredVersion`, `spec/version.rs` |
| `default_table` | no | The table a reader shows when the caller names none; the automatic table of the transaction loop when absent. | `Spec::default_table`, `spec_load/default_table.rs`, `api/default_table.rs` |

### `blocks.<name>`

A block holds four keys. Each one is optional except `forms`.

| Key | Required | Meaning |
|-----|----------|---------|
| `forms` | yes | The position of each concept, by segment id and then by concept name, such as `"NM1": {"id": "9"}`. |
| `ids` | no | The segment that carries the block's extra ids, with `segment`, `qualifier` and `value` positions. `party_ids` lists one row per such segment of the loop instance a party's segment opens, when its qualifier is a key of `id_kinds` and its value is not empty. |
| `roles` | no | The entity codes the block names, by code: `{"name": "...", "patient": true}`. |
| `id_kinds` | no | The id qualifiers the block names, by qualifier, with the same `name` and `patient` keys. |

Under a mask, `parties` hides the name and id of a party whose role has `"patient": true`, and the id
of a party whose id kind has it. A role or id kind written without the key counts as not patient
data, so a block of your own must mark every code that names a patient. A code the block does not name at all is hidden. See
[Parties](../python/without-patient-data.md#parties).

```json
"blocks": {
  "party": {
    "forms": {
      "NM1": {"entity_code": "1", "name": "3", "id": "9"},
      "N1": {"entity_code": "1", "name": "2", "id": "4"}
    },
    "ids": {"segment": "REF", "qualifier": "1", "value": "2"},
    "roles": {"QC": {"name": "patient", "patient": true}},
    "id_kinds": {"SY": {"name": "ssn", "patient": true}}
  }
}
```

A block is checked when the spec loads: each form and the ids name a segment the spec defines, and each position an element of it, or a component when the element is a composite. The table `parties` reads the `party` block.

### `version`

| Key | Meaning | Rust |
|-----|---------|------|
| `segment` | Id of the segment that carries the version, for example `GS`. | `DeclaredVersion::segment` |
| `element` | Position of the element that holds it, for example `8`. | `DeclaredVersion::element` |
| `values` | The values of that element the spec covers. When left out, the codes of that element in `segments`, in the order written. | `DeclaredVersion::values` |

`segment` and `element` are required. The first segment with that id decides.

### `loops.<name>`

| Key | Required | Meaning | Rust |
|-----|----------|---------|------|
| `parent` | no | Name of the enclosing loop, or a list of loops (`["2000B", "2000C"]`); none for a top-level loop. A list is read as one copy of the loop, and of every loop under it, under each parent, all under the same name; a list may not be empty, repeat a loop or name one that does not exist, and the copies of a spec may not pass 4,096 loops, nor a weight of 65,536, where each copy weighs one plus one for each occurrence, element entry and code it lists. The paragraph after the `trigger` table says how it reads. | `LoopDef::parent`, `spec_load/build_copies.rs` |
| `trigger` | yes | The segment that opens the loop (see below). | `Trigger`, `spec/loops.rs` |
| `occurrences` | no | The named places segments take in the loop (see below). | `OccurrenceDef`, `spec/occurrences.rs` |
| `usage` | no | `required` or `situational` (the default): whether every instance of the parent holds an instance of this loop. | `Usage`, read by `check/occurrences.rs` |
| `max` | no | Most instances under one parent instance; at least 1. | `LoopDef::max`, `check/occurrences.rs` |
| `under` | no | For a loop whose `parent` lists several loops, its own `usage` and `max` under some of them, by parent name: `{"<parent>": {"usage": "required", "max": 1}}`. Each defaults to the loop's own. | `UnderModel`, `spec_load/build_loops.rs` |
| `end` | no | The segment that closes the loop; the loop captures it. It cannot be the trigger's segment. | `LoopDef::end`, `engine/mod.rs` |
| `control` | no | What the `end` segment must agree on with the trigger; needs `end`. | `Control`, `spec/loops.rs`; checked by `check/mod.rs` |

`trigger`:

| Key | Required | Meaning |
|-----|----------|---------|
| `segment` | yes | Segment id. |
| `where` | no | Conditions on the segment's elements: `{"<position>": "<value>"}`, or a list of values at a position: `{"1": ["DN", "P3"]}`, any of which holds. All positions must hold. Sibling loops that select at one position of the same segment may not share a code unless their lists are equal. An occurrence the trigger opens on has a qualifier that holds exactly the trigger's codes. |

A loop under several parents is compiled to one copy per parent, each copy under its parent's
copies, so the compiled spec stays a tree. Every copy keeps the loop's name: reading opens the copy
under the innermost open parent that holds the loop, instances are numbered across all copies
(`2300#3` is the third `2300` of the file, whichever parent holds it), and a table, a balancing rule or a batch that names the
loop reads every copy. A guide sets a copy's `usage` and `max` with `under`, keyed by the parent.
A table on the loop refers to every table above any of its copies. Writing a declared table anchored on such a loop, or
its column that reads it under several parents at once, is refused with the loop and its parents; an
automatic table on it is written.

`control`, four required keys and one optional (this is how `ST`/`SE`, `GS`/`GE` and `ISA`/`IEA` are checked):

| Key | Meaning |
|-----|---------|
| `opener_element` | Position of the control number in the trigger, for example 2 for `ST02`. |
| `closer_element` | Position of the same number in the `end` segment, for example 2 for `SE02`. |
| `count_element` | Position of the count in the `end` segment, for example 1 for `SE01`. |
| `count` | What the count counts: `segments` (trigger to end, both included) or `children` (child loop instances). |
| `fields` | Optional. The caller's field each element of the trigger carries, `{"<position>": "<field>"}`: `sender_qualifier`, `sender_id`, `receiver_qualifier`, `receiver_id`, `application_sender`, `application_receiver`, `date`, `time` or `usage_indicator`. Not on `opener_element`, one element per field, on an element the trigger segment defines, and not on ISA11, ISA12 or ISA16 of the top loop, which the syntax layer owns (the repetition separator, the version and the component separator). |

### `loops.<name>.occurrences.<name>`

An occurrence is a named place for a segment inside a loop. The occurrence the loop's trigger
opens on has the lowest `pos` of its loop.

| Key | Required | Meaning | Rust |
|-----|----------|---------|------|
| `segment` | yes | Segment id. | `OccurrenceDef::segment` |
| `pos` | yes | Order inside the loop; see "how positions are numbered" above. | `OccurrenceDef::pos` |
| `block` | no | The block this occurrence is an instance of, e.g. `"party"`. The block must be declared under `blocks` and have a form for the occurrence's segment. The `parties` and `party_ids` tables and the mask read the `party` block. | `OccurrenceDef::block` |
| `usage` | no | `required` or `situational` (the default). | `OccurrenceDef::usage` |
| `max` | no | Most times it may repeat in one instance. | `OccurrenceDef::max` |
| `qualifier` | no | Tells this occurrence apart from others of the same segment in the loop. | `Qualifier` |
| `elements` | no | How the occurrence narrows its segment's elements, by `"<element>"` or `"<element>-<component>"`: an entry with any of `usage` (`required` or `situational`), `min`, `max` and `codes`, each replacing the element's for a segment at this occurrence. An entry only narrows: `situational` is refused on an element that is required, `min` and `max` stay inside the element's lengths, and `codes` is a subset of the element's `codes` when the element has any (on an element with none, it may hold any codes of the element's type) and fits the lengths that apply. `codes`, `min` and `max` are refused at the qualifier's own place. | `OccurrenceDef::elements` |

`qualifier`: `element` (required), `component` (optional) and `codes` (required, the values
that identify the occurrence). Two occurrences of one segment in a loop need qualifiers on the
same place with no code in common. Occurrences are checked by `check/occurrences.rs`; columns and
balancing rules refer to them by name.

### `segments.<id>.elements.<position>`

A segment takes three keys: `elements`, [`syntax`](#segmentsidsyntax) and
[`hierarchy`](#segmentsidhierarchy). An element or a
component takes these keys:

| Key | Required | Meaning | Rust |
|-----|----------|---------|------|
| `name` | yes | Name used downstream; unique among its siblings. | `ElementDef::name` |
| `type` | yes | `AN`, `ID`, `N0` to `N9`, `R`, `DT` or `TM`. | `ElementType`, `spec_load/segments.rs` |
| `usage` | no | `required`: the element must be present and not empty; `situational` (the default) lets it be absent or empty. | `ElementDef::required` |
| `min`, `max` | no | Length bounds, counted as X12 counts them (digits only for `N` and `R`). | `ElementDef` |
| `scale` | no | Decimal places of an `R` element, 2 by default, at most 18. Only `R` accepts it. | `ElementType::R` |
| `codes` | no | The values the element may hold: non-empty, no empty or repeated code, each within `min` and `max`. Refused on `N0` to `N9` and `R`, and on an element with `composite`. | `ElementDef::codes` |
| `max_repetitions` | no | The most times the element may repeat in one segment, at least 1. Left out, the element does not repeat. Refused on a component: a composite repeats whole. | `ElementDef::max_repetitions` |
| `composite` | no | Components by position, with these same keys but `max_repetitions`. Only on `AN`, and not nested. | `ElementDef::composite` |

The element checks of `project` and the writer's formatting read these.

An element whose `max_repetitions` is above 1 is split on the repetition separator the file
declares, and each repetition is checked as the element. A column reads it whole, as a list of
values, or of records when it is a composite, with one field per component (`ctx01_01`). A file
that declares no separator, as a 4010 one, has one repetition per element. In an element that does
not repeat, the separator is text like any other. More repetitions than the limit are all kept and
reported as `RepetitionsOverMax`. The writer joins the list with the interchange's separator. A
qualifier or a condition on such an element compares its whole text, separators included.

### `segments.<id>.syntax`

A list of syntax rules between the segment's elements, each a string in X12 notation: one letter
for the kind, then each element position as two digits (`P0304` is kind `P` over elements 3 and 4).
An element is present when it holds a non-empty value.

| Letter | Kind | The rule |
|---|---|---|
| `P` | paired | If any of the elements is present, all are. |
| `R` | required | At least one of the elements is present. |
| `E` | exclusion | At most one of the elements is present. |
| `C` | conditional | If the first element is present, every other is. |
| `L` | list conditional | If the first element is present, at least one of the others is. |

A rule names at least two positions, from `01` to `99`, none twice. Each position is an element the
segment defines in `elements`, and the same rule is not listed twice; a rule that breaks one of
these is refused with the segment and the rule in the error. In a stack the check runs after each
package, so the error names the package that left the rule invalid: an edition that removes an
element also drops the rules that name it.

```python
import json
import oxedi

spec = oxedi.Spec.builtin().patch({"segments": {"N1": {"syntax": ["R0102", "P0304"]}}})
print(json.loads(spec.to_json())["segments"]["N1"]["syntax"])
```

```text
['R0102', 'P0304']
```

oxedi checks a file against the rules when it reads it. A segment that breaks one is a SNIP 2
`SyntaxRuleBroken` [diagnostic](../python/diagnostics.md), one per broken rule, with the elements at
fault. The built-in 835 dictionary declares `P0304` for `N1`, so a payer `N1` with `N103` and no
`N104` reports:

```text
SNIP 2 · syntax rule P0304 of N1 is broken: N103 and N104 go together, and N104 is missing or empty · segment #7, element 4 · at interchange#1/group#1/transaction#1/1000A#1 · datum ""
```

A segment that no loop holds is not checked: it is an unknown segment, and that is what it reports.

When oxedi writes a file, a spec whose tables cannot keep a rule (they write one side of it and
nothing writes the other) is refused, and a row that breaks a rule is a finding on its column, which
`allow_findings=True` writes anyway: see
[When the writer refuses a file](../python/when-write-refuses.md#a-spec-that-cannot-keep-a-syntax-rule).
The built-in 835 dictionary declares the rules of its segments, and the 4010 edition drops those that
name an element it removes.

### `segments.<id>.hierarchy`

Optional. The elements that make the segment a hierarchical level, as the X12 `HL` segment is:
`{"id": <position>, "parent": <position>, "child_code": <position>}`, each a 1-based element
position.

| Key | Meaning |
|---|---|
| `id` | The element that holds the level's id. |
| `parent` | The element that holds the id of the level it sits under, its parent pointer. |
| `child_code` | Optional. The element that says whether levels sit under this one: `1` when some do, `0` when none does. |

They are simple elements the segment defines in `elements`, not a `composite`, since each holds
one value, and they are different elements; a hierarchy that breaks one of these is refused
with the segment in the error. In a stack the check runs after each package, as for `syntax`: an
edition that removes one of the elements also drops the hierarchy.

```json
{"segments": {"HL": {"hierarchy": {"id": 1, "parent": 2, "child_code": 4}}}}
```

A loop whose trigger segment declares a hierarchy is a hierarchical level. The levels count from 1
within each instance of the nearest loop above them that is not a level itself (the transaction, in
the 837), and each level's parent pointer names the level the file's order nests it under; a top
level carries none. Reading a file checks each level as it opens, with two SNIP 2
[diagnostics](../python/diagnostics.md): `HierarchyIdOutOfSequence` for an id that is not the level's
number, and `HierarchyParentMismatch` for a parent pointer that does not name the level it sits
under, or one on a top level. Their text names the element and what to write: the id the level
should carry, or the level the pointer should name, by its loop and ordinal as a loop path writes
them. The id or pointer as written is only their datum, which a mask rewrites, and the text never
quotes the id written on another level. An empty id or pointer is left to the
element's own usage, and a level opened without its trigger has no id to check. Writing reads the
file back, so a written level that breaks either is a finding on its column. Reading does not check
the child code.

Writing fills the ones that are null: the id with the level's number, the parent pointer with the id
written on the level above it (empty on a top level), and the child code with `1` or `0`. A given
value, empty text included, is written as given.

### `tables.<name>`

A table's name is not `diagnostics`, `file`, `segments`, `elements`, `*` or `edges`, and a loop that gets an
automatic table is not named like one: the spec is refused when it loads.

| Key | Required | Meaning | Rust |
|-----|----------|---------|------|
| `loops` | yes | The anchors: one row per instance of each listed loop. In a table without `segment`, no anchor may sit inside another, and a loop anchors only one such table. A table refers to every table above any of its anchors; a row that does not sit under one of them holds null there. | `TableDef::loops` |
| `ref` | no | The name of the column that tables below this one use to refer to a row of it: it holds that row's `row`, the 1-based ordinal of its loop instance. Defaults to the table's name; unique among tables. | `TableDef::reference` |
| `segment` | no | One row per occurrence of this segment in an anchor, instead of per loop instance. | `TableDef::segment` |
| `repeat` | no | One row per element group of `segment`; needs `segment`. | `Repeat` |
| `columns` | no | The declared columns, by name. | `ColumnSource`, `spec_load/columns.rs` |
| `phi_seed` | no | Name of one column flagged `"id"`; its value decides how far the row's dates shift. | `TableDef::phi_seed`, `spec_load/phi.rs` |

`repeat`, both required: `from` (position of the first group's first element) and `step`
(elements per group). Both are at least 1.

The names `row`, `loop` and `segment` are reserved for columns and for `ref`. A table without
`segment` whose `loops` have several names gets a `loop` column after `row`, with the name of
each row's anchor loop: ordinals count each loop name apart, so `row` and `loop` together tell
its rows apart; no table may sit under such a table, since its reference column would hold
an ordinal without its loop name. The name `edges` is
reserved as a table name and as a `ref`: every spec lists the automatic `edges` table after the
tables it declares.

The core also derives an [automatic table](../reference/tables.md#automatic-tables) from the loops
and occurrences of the spec and the segments of its dictionary, the first time something asks for
every table. A declared table may not take the name of an automatic table: the loop's name, or
the loop's name, `_` and an occurrence's name, or `parties` or `party_ids` when the spec marks a party. A loop that gets an automatic table (a root, or one that
repeats) may not be named `row`, `loop`, `segment` or `edges`, which the spec refuses when it
loads. Two automatic tables of one name, or two columns of one automatic table with one name, are
refused when the tables are first asked for, with the names to change. The rows of a table are built by `oxedi_core::project`.

### `tables.<name>.columns.<name>`

A column has exactly one source: `element`, `group_element` or `segment_index`.

| Key | Meaning |
|-----|---------|
| `element` | Position of the element to read. |
| `component` | Position of the component of a composite element (with `element` or `group_element`). Refused, as `group_element` is, on an element that may repeat: its column is the list of its repetitions. |
| `group_element` | Offset inside the group of a `repeat` table, from 0 to `step - 1`. Needs `repeat`. |
| `segment_index` | `true` reads the index of the segment instead of a value. Cannot take `component`. |
| `segment` | Id of the segment to read. A column of a table without `segment` names `segment` or `occurrence`. |
| `where` | Conditions on its elements: `{"<position>": "<value>"}`; with `segment`. |
| `occurrence` | Name of an occurrence of the reading loop, instead of `segment`; it excludes `segment` and `where`. |
| `loop` | The loop to read from, inside the anchor or above it; the anchor loop when absent. |
| `pick` | Which match to take: `"first"` (the default), `"last"` or a position counted from 1. Needs `occurrence`, on an occurrence that can repeat (not `max: 1`); a position cannot pass its `max`. |
| `phi` | `"clear"`: the column holds no patient data, on any column. `"name"`, `"id"` or `"date"`: the column holds patient data, hidden by a mask. `name` and `id` need a text column, `date` a date column; refused on an envelope control or count element. Absent: the party block's state on a party's column, else hidden by its type, except a segment index or an envelope control element, which stays as read. |

In a table with `segment`, the column reads that segment only, so `segment`, `where`,
`occurrence`, `loop` and `pick` are rejected. See [Choose where a column
reads](#choose-where-a-column-reads) and [Classify columns](#classify-columns).

### `balancing.<name>`

A rule holds when, in every instance of the `per` loop, both sides add up to the same amount
to the last decimal place. A failure is reported as a diagnostic by `check/balance.rs`.

| Key | Required | Meaning | Rust |
|-----|----------|---------|------|
| `per` | yes | The loop whose every instance is checked. | `BalanceRule::per` |
| `target` | yes | The amounts the rule expects: a list of values. | `BalanceTerm` |
| `sum` | yes | The amounts that must add up to the target: a list of values. | `BalanceTerm` |

A value of `target` or `sum` takes `occurrence` (required, the name of an occurrence),
`elements` (required, positions to read), `loop` (optional, a loop below `per`; `per` itself
when absent), `component` (optional) and `sign` (`"+"`, the default, or `"-"`). Every
appearance of the occurrence adds to its side.

### `default_table`

`default_table` names one of the tables of the spec, declared or automatic; a patch that removes that table must
change `default_table` too, or it fails to load with an error that names the table. The built-in
835 declares:

```json
"default_table": "claims"
```

The built-in 837P declares `"2300"`, the automatic table of its claims.

A spec that declares none has the automatic table of its innermost envelope loop as its default:
`transaction`, with one row for each `ST`, in the built-in guides. `read_x12` reads it when the
tables it reads include it, which is when the spec declares no table of its own; otherwise
`table_name` must name a table, and the error lists them.
