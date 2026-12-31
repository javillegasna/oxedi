# Architecture

A ten-minute map of the code for contributors. For using oxedi, read the
[README](README.md) and the [guides](docs/index.md); for how to build, test and send a change,
read [CONTRIBUTING.md](CONTRIBUTING.md).

## What oxedi is

oxedi reads X12 835 remittance and 837P claim files into typed tables and writes the tables back into
a file. The
core is a Rust library with no I/O; Python and DuckDB are thin bindings over it, and the browser
viewer (`ui/`) runs the DuckDB extension. One promise shapes everything: **every input byte lands in exactly one segment's raw bytes,
and nothing is dropped**. Input the parser does not understand is kept and reported as a
diagnostic, never skipped.

```mermaid
flowchart LR
  specs["specs/ JSON packages"]
  subgraph core["oxedi_core"]
    api["api/ door"]
    stages["stage modules"]
  end
  py["oxedi_py"]
  dk["oxedi_duckdb"]
  ui["ui/"]
  py -->|only path| api
  dk -->|only path| api
  api --> stages
  specs -->|loaded as data| stages
  dk -->|built for DuckDB-WASM| ui
  classDef door fill:#cfe8ff,stroke:#1d4ed8,color:#111
  classDef data fill:#fde9b8,stroke:#b45309,color:#111
  class api door
  class specs data
```

The structure of each transaction set is data, not code. Loops, segments, tables and balancing rules live in
JSON packages (`crates/oxedi_core/specs/`, one file per package id). No code in the core is
specific to the 835 or the 837P beyond loading those files (the rule is in
[CONTRIBUTING.md](CONTRIBUTING.md#code-conventions)).

| Crate | What it is | Depends on |
|---|---|---|
| `crates/oxedi_core` | The parser, checker, projector and writer. Sans-IO: bytes in, values out. | The sans-IO rule in [CONTRIBUTING.md](CONTRIBUTING.md#code-conventions) lists them |
| `crates/oxedi_py` | The Python package `oxedi` (Rust in `src/`, Python in `python/oxedi/`). | core, `pyo3`, `arrow-*` |
| `crates/oxedi_duckdb` | The DuckDB extension `oxedi`, on DuckDB's C API. | core, `libduckdb-sys` |
| `ui/` | The browser viewer `<oxedi-viewer>`, a Lit and TypeScript package (not a crate). | the extension built for DuckDB-WASM |

### Start reading here

Start at the `//!` header of `crates/oxedi_core/src/lib.rs` (one paragraph per layer), then
`crates/oxedi_core/src/process/mod.rs` (where the layers meet). Every core folder's `mod.rs` lists
what each of its files holds, and `crates/oxedi_core/tests/architecture/table.rs` lists which
module may use which.

`api/` is the door a binding uses, and the only core path a binding names. It owns the read, batch
and lookup options with their defaults as typed values (`SpecChoice`, `DelimiterChoice`,
`SegmentChoice`, `BatchBy`, `Identity`), and builds the `file`, `segments` and `elements` tables (`file_table`, `segments_table`,
`elements_table`), the three tables about the file itself instead of its data. The last two give rows for
the segments a `SegmentChoice` names: `elements_table` reads only those, and `segments_table` runs the loop
engine up to the last of them, since a segment's loop depends on the ones before it. `elements_table` splits each
segment's text with the segment parser's own splitter (`element::Pieces`) and restates only its
choice between a simple element and a composite, which `tests/elements_table.rs` holds to the parser. For the `*` table it gives the type of its one column
(`every_type`) and every table of a file, spelled out (`every_tables`). It re-exports the types a binding takes and gives.

`TableSource` (`api/source.rs`) is every table a read gives alone, as one closed type: a table of the
spec, `file`, `segments` or `elements`, the last two holding their `SegmentChoice`. `TableSource::of`
turns a name and a choice into a value once and refuses what is none (`TableSourceError`): a range of
segments for a table with no row per segment, and `diagnostics` and `*` (`WholeRead`), which only a
read of the whole file gives. The value says its columns, whether a file must be of the spec's
transaction set (`checks_transaction`) and reads its rows (`read`, failing with `TableReadError`), so a
binding translates its arguments into it and the `Table` into its format, and decides nothing about
tables.

The stage modules stay public for the core's tests, benches and Rust tools. The architecture
test holds the bindings to the door (see [CONTRIBUTING.md](CONTRIBUTING.md#code-conventions)).

## Pipelines

### Reading: bytes to tables and diagnostics

```mermaid
flowchart LR
  B[bytes] --> D[Document<br/>delimiters from ISA,<br/>one span per segment]
  D -->|one Segment at a time| E[LoopEngine]
  E -->|Events| P[Projector]
  E -->|Events| C[StructureChecker]
  P --> T[Tables]
  C --> G[Diagnostics]
  P --> G
  E -.->|Events| TB[TreeBuilder → LoopTree]
```

One read, step by step:

```mermaid
sequenceDiagram
  participant K as caller
  participant A as api::read
  participant D as Document
  participant P as Processor
  participant E as LoopEngine
  participant C as StructureChecker
  participant J as Projector
  K->>A: bytes, options
  A->>D: parse (delimiters from the ISA, one frame per segment)
  A->>A: choose the spec (SpecChoice::choose)
  A->>P: Processor::run(spec, document, mask)
  loop each Segment
    P->>E: feed the segment
    E-->>P: Events
    P->>J: Events (projector.on)
    P->>C: Events (checker.on)
    C-->>P: diagnostics (first in Output)
    J-->>P: its diagnostics
  end
  P->>E: finish (closes open loops)
  P-->>A: Tables and diagnostics (masked when a Mask is set)
  A-->>K: Reading (document, spec, tables, diagnostics)
```

Each stage has one module. Look one up here:

| Stage | Type | Module | What it adds |
|---|---|---|---|
| Document | `Document::parse` | `document/` | Keeps the input and one span per segment. A segment is parsed only when asked for. |
| Delimiters and trivia | `Delimiters::from_isa_after_leading_trivia` | `delimiters/`, `trivia/` | Reads the delimiters from the ISA header. `trivia/` splits off the leading byte order mark and whitespace. |
| Frame | frames | `frame/` | Cuts the input into one frame per segment. It takes the segment terminator and the release byte, not the delimiters. |
| Tokenizer | `Tokenizer` | `tokenizer/` | Yields the same segments lazily, for streaming. |
| Segment | `Segment` | `segment/` | The id, the elements and `raw`: every byte from the end of the previous segment to its own terminator, trivia (line breaks, a byte order mark) included. Concatenating every `raw` gives the input back. |
| Serializer | `SegmentSerializer` | `segment/serializer/` | The inverse of parsing. It owns the separators, the terminator, the escape and whether trailing separators are kept or trimmed. The table writer's segments go through it too (`write_segment` in `write/render.rs`). |
| Engine | `LoopEngine` | `engine/` | A state machine driven by the spec. For each segment it emits `Event`s: `LoopOpened`, `LoopClosed`, `Captured`, `Unmatched`, `Empty`. |
| Instance | `Instance`, `InstanceId` | `engine/` | One numbered occurrence of a loop, with its ordinal in the stream and its parent. Each `Event` names the `Instance` it concerns. `Captured` also names the occurrence of the loop the segment matched (`Spec::occurrence_of`, through the index of `spec/occurrence_index.rs`). `LoopEngine::path` lists the instances open now. |
| Lineage | `lineage`, `named_lineage` | `engine/lineage.rs` | `lineage` gives the path of an instance from the open instances and the events of one step. `named_lineage` gives it as loop names and ordinals. |
| Processor | `Processor`, `Processor::run` | `process/` | Feeds each segment to the engine, then hands the events to the projector and the checker. `Processor::run` does this over a whole `Document`. |
| Projector | `Projector` | `project/` | Reads the occurrence of the captured segment from the event and the loop path of its diagnostics from `named_lineage` over the engine's open path. A row of a table of loops has the ordinal of its loop instance as `row`; a table of segments counts its rows from 1. It also keeps a stack of the open instances (`project/edges.rs`), so each instance that opens inside another adds one row to the `edges` table. It fills the tables of the `TableSet` it is built with: the declared ones through the spec's own read index, `TableSet::All` through that index and the one of the automatic tables. |
| Element checks | | `project/check.rs` | Checks every element the spec defines: required, type, length, code list, components; then the segment's syntax rules on which elements are present. |
| Table fill | | `project/fill.rs`, `spec/read_index.rs` | Fills the spec's tables through the spec's read index: per segment id and loop, the columns the captured segment feeds, each with its place, conditions and pick, and the elements some column reads. An element no column reads is checked but not kept. |
| Repetitions | | `project/lists.rs` | Splits an element that may repeat, checks each repetition and builds the list its column holds. |
| Structure checker | `StructureChecker` | `check/` | Reports unknown segments, implicit and unterminated loops. It takes the loop path of its diagnostics from `named_lineage` over the engine's open path. |
| Control | | `check/control.rs` | Envelope counts and control numbers. |
| Occurrences | | `check/occurrences.rs` | Occurrence counts and order. |
| Balance | | `check/balance.rs` | Amounts that do not balance. |
| Hierarchy | | `check/hierarchy.rs` | The ids and parent pointers of hierarchical levels against the nesting, checked as each level opens. |
| Result | `Tables`, `Vec<Diagnostic>` | `column/`, `diagnostic/` | `Tables` are Arrow-shaped columns, each row pointing at the `row` of the table that encloses it. The `edges` table comes last and relates every loop instance that has a parent to its parent; its loop and kind columns are coded (`Coded`). |

**The order inside `Processor::feed` is a contract.** Both consumers read the events alone, so the
projector and the checker do not depend on each other. The checker's diagnostics come first in
`Output`, then the projector's.

When a `Mask` is set, the projector masks the datum of every diagnostic about a place a
patient-data column reads, the checker's included, before they leave the processor. Change this
order and the goldens change.

The loop tree is not built by the processor. A caller that wants it folds the events into a
`TreeBuilder` in the same pass or calls `LoopTree::build`.

#### Which spec reads a file

A read takes a `SpecChoice`. `Declared` is the built-in of the version the file declares in `GS08`,
else `Builtin::fallback`; `Given` is the caller's spec.

```mermaid
flowchart TD
  SC["SpecChoice (api/choice.rs)"] --> DE[Declared]
  SC --> GI[Given]
  DE --> G8["GS08 of the file"]
  G8 --> SEL["Builtin::select"]
  SEL --> F{built-in found?}
  F -->|yes| BI[that built-in]
  F -->|no| FB["Builtin::fallback"]
  GI --> CS["the caller's spec"]
```

`Builtin::select` (`spec_load/builtin.rs`) shares its choice code with `Spec::select`
(`spec/version.rs`). A binding never calls either function: the default identity is
`Identity::fallback()`, named once in the core.

The registry is keyed by package identity (`Builtin::get`, the id of a built-in's top package) and
holds no list of its own: `build.rs` embeds every JSON file under `specs/`, and `registry`
(`spec_load/builtin.rs`) finds the rest from the packages' headers. A built-in's top is the package
of its guide that no other package of the same guide builds on, and its stack is the one
`Stack::resolve` gives. The built-ins are in this order: the default set (the 835), then by set;
the newest release first; a guide with views before one without; then the latest guide name, so an
addendum comes before the guide it amends. A call that leaves out the guide takes the first.

The version each built-in declares is read from its packages' values, so choosing one for a file
compiles none: a built-in compiles when its spec is first read (`LazySpec`). Two sets can share a
version, as a request and its response do; then the transaction header (ST01) tells them apart.
`Builtin::find` looks one up by the transaction set and version that identity names, and
`api::builtin(Identity)` is the door's lookup.

After the read, `oxedi.parse`, `oxedi.parse_file` and `read_x12` call
`api::check_transaction` (`api/transaction.rs`). It refuses, as `OtherTransaction` (`spec/transaction.rs`),
a file of another transaction set than the spec: its first `GS08` declares none of the spec's
versions and its transaction header holds a code outside the spec's, such as an 837 read with an
835 spec. `oxedi.stream` asks the same rule through `Batches::check_transaction` before its first
batch, which reads the stream's segments up to the one that settles the answer and builds no index.
`oxedi.parse_document` does not check.

### Writing: tables to bytes

`write::write_with_findings` (`write/writer.rs`) runs two phases.

```mermaid
flowchart LR
  subgraph compile["Compile the plan"]
    wt["WrittenTables::of"] --> wp["WritePlan::of"]
    wt -.->|declared and automatic together| mx["MixedTables"]
    pl["column places (spec/places.rs)"] --> wp
    wp -.->|spec cannot be written| pe["PlanError with its Refusals"]
  end
  subgraph run["Write the tables"]
    tb[tables] --> bd[bind] --> ns[nest] --> lo["Layout::new"] --> em["Emitter::run"] --> by[bytes]
    by --> rb["Processor::run read-back"] --> fr["Finding::ReadBack"]
  end
  wp --> bd
  bd -.-> uk["UnknownTable, UnknownColumn"]
  em -.->|a value holds a delimiter| sk[skip the read-back]
  ns -.-> fi["findings"]
  em -.-> fi
  fr --> fi
  fi --> st["write::write: WriteError::Findings"]
  classDef bad fill:#fcd5d5,stroke:#b91c1c,color:#111
  class pe,mx,uk,fi,st bad
```

**Compile the plan.** `WritePlan::of` (`write/build.rs`; `WritePlan::new` for the declared tables) builds the plan from each column's
place (`spec/places.rs`), the place the reader reads: the occurrence a column lands in
(`write/codes.rs`), the loop it reads and how that loop gets its instances.

The places are compiled once with the spec; the plan itself is built from them at the start of
each call. A spec that cannot be written is refused with a `PlanError` holding every `Refusal`
(`write/refusal.rs`).

**Write the tables.** Look up which file raises what:

| Step | Function | File | What it can raise |
|---|---|---|---|
| Choose | `WrittenTables::of` | `write/written.rs` | Deduces which tables the write reads, the declared or the automatic ones, from the names given; one of each is `WriteError::MixedTables`. The plan is compiled for that set. |
| Bind | `bind` | `write/data.rs` | Matches the caller's tables and columns to the spec's. A table the spec does not define comes from `Spec::require_table` as `UnknownTable`. A column it does not have is an `UnknownColumn` from `spec::require_column` over `table_columns`. Both errors are in `spec/unknown.rs`, held by `WriteError`. `TableDef::require_column` is the same lookup over the declared columns only; the bindings call these instead of searching. `parties` and `party_ids` are not bound. |
| Edges | `read_edges`, `Lineage`, `checked_edges` | `write/edges.rs`, `write/lineage.rs`, `write/settle.rs` | Reads a given `edges` table and checks it against the spec (`edges.rs`), keeps the edges of the rows the tables hold (`lineage.rs`) and checks them against the reference columns (`settle.rs`), in this order: its shape, the rows it names, its agreement with the columns. The first fault of the first check that fails is a `WriteError`. An empty reference column of a table anchored on a loop takes its value from the edges. |
| Envelope rows | `WrittenTables::check_envelopes` | `write/written.rs` | For automatic tables: a table on an envelope loop with no rows is `Finding::NoEnvelopeRow`, and a second interchange row is `WriteError::SeveralInterchanges`. |
| Nest | `nest` | `write/nest.rs` | Nests the rows under the rows above them by their reference columns. A row goes under the nearest `Holder` it refers to: a claim of the 837P under its patient, or under its subscriber when it names no patient. A row that refers to none is `Finding::MissingParent`, and one whose other references disagree with its parent's is `Finding::MismatchedReference`. A declared table on a loop under several parents is refused (`write/parents.rs`). |
| Layout | `Layout::new` | `write/layout.rs` | Works out the order of segments and loops. |
| Emit | `Emitter::run` | `write/emit.rs` | Walks the loops and writes the bytes, recording which cell each written element came from. A null id, parent pointer or child code of a hierarchical level is filled from the walk (`write/hierarchy.rs`). |
| Read back | `Processor::run` | `read_back` in `write/writer.rs` | Reads the written bytes back. Every diagnostic of that read becomes a `Finding::ReadBack` whose `ValueOrigin` (`write/finding.rs`) names the cell, row or envelope field behind it, when it can be traced. |

An envelope loop's trigger takes each element from these sources, in this order:

1. the control number;
2. the delimiters (the header positions of `delimiters/header.rs`, on the top loop's trigger);
3. the caller's `Envelope` through the loop's `control.fields`;
4. the declared version;
5. else the element's rule at the trigger's occurrence (`write/envelope.rs`).

`write/mod.rs` lists what every file of the folder holds.

`write::write` is the strict form: any finding turns into `WriteError::Findings` and no bytes
are returned. Findings from the writer itself (a value holding a delimiter, a broken
reference) come before the read-back ones. The read-back is skipped when a value holds a
delimiter, because the file then splits where the data does not.

### Problems: text in one place, one shape

```mermaid
flowchart LR
  subgraph Layers["Layers raise data"]
    r["reading<br/>Diagnostic"]
    w["writing<br/>Finding · Refusal · WriteError"]
    l["loading and tools<br/>SpecError · KitError · …"]
  end
  subgraph P["problem/"]
    t["text: every Display and remedy"]
    s["shape: Problem<br/>kind · place · detail"]
  end
  subgraph B["Bindings"]
    py["Python"]
    dk["DuckDB"]
  end
  r --> P
  w --> P
  l --> P
  s --> py
  s --> dk
  classDef s fill:#cfe8ff,stroke:#1d4ed8,color:#111
  class t,s s
```

The layers raise typed values (the rule, the place, the offending value) and never prose.
`problem/` (`problem/mod.rs` lists its files) writes every `Display` and `Refusal::remedy`.
`problem/shape/` gives each of the nine families (`Diagnostic`, `Finding`, `Refusal`,
`WriteError`, `SpecError`, `DocumentError`, `KitError`, `MaskError`,
`CaseFault`) the trait `Problem`:

- `kind` is the variant's name, a stable word.
- `place` is a `Place`: a file position (`FilePosition`: a segment or the end of the stream), a
  spec entry (`SpecPlace`), a cell, an envelope field, a package, a kit, or nowhere.
- `detail` is a `Detail`: a diagnostic's level, rule, datum, origin and code; a finding's
  value origin and read-back diagnostic.

The bindings read `kind`, `place` and `detail` instead of matching a family's variants. An
`impl Display` or a `render_*` function outside `problem/` fails the architecture test unless
`tests/architecture/table.rs` lists it in `NOTATION` or `RENDERERS`, with its reason; the rule is
in [CONTRIBUTING.md](CONTRIBUTING.md#code-conventions).

## From the spec JSON to code

The spec files are packages under `crates/oxedi_core/specs/`, each at the path of its id: a header
(`format`, `id`, `layers`, `bases`) around a spec of the layers it holds (see
[Packages and layers](docs/customize/packages.md)).

```mermaid
flowchart BT
  env5["envelope 005010"]
  dic5["dictionary 005010"] -->|bases| env5
  blk5["blocks 005010"] -->|bases| dic5
  ts5["transaction-set 835"] -->|bases| blk5
  gd5["guide X221A1"] -->|bases| ts5
  vw5["views X221A1: top of 5010"] -->|bases| gd5
  pt["patch edi-835-parser"] -->|bases| vw5
  env4["envelope 004010"] -->|edition of| env5
  dic4["dictionary 004010"] -->|edition of| dic5
  dic4 -->|bases| env4
  gd4["guide X091A1: top of 4010"] -->|bases| vw5
  gd4 -->|bases| dic4
  ts7["transaction-set 837"] -->|bases| blk5
  gd7["guide X222A1"] -->|bases| ts7
  vw7["views X222A1: top of the 837P"] -->|bases| gd7
  classDef top fill:#cfe8ff,stroke:#1d4ed8,color:#111
  classDef ed fill:#fde9b8,stroke:#b45309,color:#111
  class vw5,vw7,pt top
  class env4,dic4 ed
  class gd4,gd7 top
```

| File | What it is | Who loads it |
|---|---|---|
| `oxedi/envelope/005010.json` | The envelope, first in every stack: the interchange, group and transaction loops and the ISA, TA1, GS, ST, SE, GE and IEA segments; each loop's `control` states its control number, count and the caller's `fields` its trigger carries. | `Builtin` (`spec_load/builtin.rs`) |
| `oxedi/dictionary/005010.json` | Every segment the 835 uses beyond the envelope's, its elements and components, on the envelope; each element's and component's name, type, scale and lengths; no usage and no codes. | `Builtin` (`spec_load/builtin.rs`) |
| `oxedi/blocks/005010.json` | The block `party`: where NM1 and N1 hold a party's name and id, the names of the entity codes and of the id qualifiers, and which of them name the patient; on the dictionary. | `Builtin` (`spec_load/builtin.rs`) |
| `oxedi/transaction-set/005010/835.json` | The 835 transaction set, on the blocks package: each loop's parent and trigger, and each occurrence's segment and position. | `Builtin` (`spec_load/builtin.rs`) |
| `oxedi/guide/005010/835/X221A1.json` | The X221A1 guide, on the transaction set: each loop's usage and maximum; each occurrence's usage, maximum, qualifier and element entries; the usage and codes of segment elements; the version; the balancing rules. | `Builtin` (`spec_load/builtin.rs`) |
| `oxedi/views/005010/835/X221A1.json` | The tables and the default table, on the guide; the top of the 5010 stack. | `Builtin` (`spec_load/builtin.rs`) |
| `oxedi/envelope/004010.json` | ISA11 type and codes, ISA12 codes, ST03 removed; an edition of the envelope that inherits the loops' `control`. | `Builtin` (`spec_load/builtin.rs`) |
| `oxedi/dictionary/004010.json` | The segments and elements 4010 removes or adds; an edition of the dictionary. | `Builtin` (`spec_load/builtin.rs`) |
| `oxedi/transaction-set/005010/837.json` | The 837P transaction set, on the blocks package (generated from pyx12's 837P map): loops under several parents, triggers that list codes. | `Builtin` (`spec_load/builtin.rs`) |
| `oxedi/guide/005010/837/X222A1.json` | The X222A1 guide, on the 837P transaction set: usage, maximum and `under` per parent; the version. | `Builtin` (`spec_load/builtin.rs`) |
| `oxedi/transaction-set/005010/{277,820,999}.json` and their `oxedi/guide/005010/` files | The other 5010 guides, on the blocks package (generated from pyx12's maps); no views, so their tables are the automatic ones and none is the default. | `Builtin` (`spec_load/builtin.rs`) |
| `oxedi-full/dictionary/004010.json` | The segments of the generated 4010 guides, on the 4010 envelope. Another author, because a dictionary's id is its author and release and `oxedi/dictionary/004010` is the 835's delta. | `Builtin` (`spec_load/builtin.rs`) |
| `oxedi/transaction-set/004010/*.json` and their `oxedi/guide/004010/` files | The generated 4010 guides, on that dictionary and on no blocks package. | `Builtin` (`spec_load/builtin.rs`) |
| `oxedi/views/005010/837/X222A1.json` | The default table (`2300`), on the guide; it declares no table, so the 837P's tables are the automatic ones; the top of the 837P stack. | `Builtin` (`spec_load/builtin.rs`) |
| `oxedi/guide/004010/835/X091A1.json` | The X091A1 guide, an edition of X221A1 (layers transaction-set and guide): occurrences, usage and codes; its versions are GS08's codes, and it inherits the version's place from X221A1. | `Builtin` (`spec_load/builtin.rs`): the stack of the packages, composed |
| `crates/oxedi_py/python/oxedi/edi_835_parser/edi_835_parser.json` | A patch package (`edi-835-parser/patch/005010/835/X221A1`) on the 5010 views, with the tables of the `edi-835-parser` compatibility layer; it renames the spec. It lives in the Python binding, as the data of `oxedi.edi_835_parser`; the core's goldens, unit tests and kit read it from there. Its kit is `tests/kits/edi-835-parser-835-005010-X221A1.kit.json`. | `oxedi.edi_835_parser` (`_patch.py`, package data), pinned by `tests/project_golden.rs` |

The built-in kits are under `tests/kits/`, one per stack top and one for the compat package. They
name fixtures and goldens the sdist does not carry, so they do not sit beside the packages.

### Two layers: the schema and its loading

A spec lives in two core modules, one layer each. The schema is the lower layer: loading depends
on it, never the reverse.

```mermaid
flowchart BT
  sl["spec_load"] --> sp["spec"]
  en["engine"] --> sp
  ck["check"] --> sp
  pj["project"] --> sp
  wr["write"] --> sp
  va["validate"] --> sl
  va --> wr
  co["conformance"] --> va
  api["api"] --> sp
  api --> sl
  bd["bindings"] --> api
  sp --x|"refused by tests/architecture/table.rs"| sl
  classDef low fill:#cfe8ff,stroke:#1d4ed8,color:#111
  classDef tool fill:#fde9b8,stroke:#b45309,color:#111
  class sp low
  class va,co tool
```

| Layer | Module | What it holds |
|---|---|---|
| Schema | `spec/` | The compiled spec: `Spec` and its index-based definitions, `LoopDef` (by `LoopId`), `SegmentDef`, `ElementDef`, `OccurrenceDef` (with an `ElementEntry` per narrowed element, its facets `Setting`s), `TableDef` with a `ColumnSource` per column, `BalanceRule` (with `Terms`, one side of it as a message names it), `Selector` (what selects a loop, an occurrence or a column's segment (`Where`), as a message names it, `spec/selector.rs`), `DeclaredVersion`. The occurrence a segment takes in a loop (`spec/occurrence_index.rs`). The columns of each table, known from the spec alone (`spec_schema`, `spec/schema.rs`). Where each column reads, compiled once with the spec (`spec/places.rs`), and what reading a file needs per loop and segment id, indexed from those places (`spec/read_index.rs`). `UnknownTable` and `UnknownColumn` (`spec/unknown.rs`). The choice of a spec by the version it declares (`Spec::select`, `spec/version.rs`). The tables of a `TableSet` (`Spec::tables_of`) and the automatic tables once derived, with their `AutomaticTablesError` (`spec/automatic.rs`). It keeps no JSON. |
| Loading | `spec_load/` | What turns JSON into a `Spec`. The typed model (`SpecModel` and every `*Model`, `spec_load/model/`) and its strict reader (`spec_load/strict/`). The compile steps. The load errors (`SpecError` and the reasons it holds). `LoadedSpec` and the merge patch. The registry of built-in specs (`Builtin`, `Version`). The package identity and the stack of packages composed into one spec, each package checked to only narrow its bases (`spec_load/package/`). The conformance kit's manifest, read strictly (`spec_load/kit/`). The spec's closed words (`spec_load/vocabulary.rs`). |

Two modules above `write` read packages for tools. `validate` (`validate::validate`) answers
whether a stack loads and what it can do. `conformance` (`conformance::run_kit`) runs a kit over
bytes.

In `tests/architecture/table.rs`, `validate` uses `spec_load` and `write`, and `conformance` uses
`validate` among others. Besides `api`, `problem` and `conformance` (which uses `validate`), no
module uses either, so the built-ins' run-time path and the browser module link neither.

The engine, the checker, the projector and the writer read the schema only. The bindings use both
layers through `oxedi_core::api` (`api::Spec`, `api::SpecError`, `api::Builtin`, …), and
the crate root re-exports nothing.

The architecture test keeps the direction. The `spec` row of `tests/architecture/table.rs` does
not list `spec_load`, so a schema file that names `crate::spec_load` fails it.

The load shortcuts `Spec::from_json`, `Spec::builtin_835` and `Spec::builtin_835_4010` are `impl Spec` blocks written
in `spec_load` (`build.rs`, `builtin.rs`). The test counts a call to one as a use of `spec_load`
(see [CONTRIBUTING.md](CONTRIBUTING.md#code-conventions)), so a schema file cannot call them
either.

`spec/mod.rs` and `spec_load/mod.rs` list which file holds what; the tests of each layer are in its
own `tests/` folder.

### Loading, step by step

```mermaid
flowchart LR
  js[JSON] --> fj["SpecModel::from_json<br/>strict reader"]
  fj -.->|refused| sf["SpecError::Format"]
  fj --> md[SpecModel]
  md --> cp["SpecModel::compile<br/>STEPS in order"]
  cp -.->|refused| se["SpecError with its reason"]
  cp --> sp["Spec: index-based"]
  md --> ls["LoadedSpec"]
  sp --> ls
  ls --> mp["merge_patch"] --> cj[canonical JSON] -->|read again| fj
  bi["built-ins: lean merge by value"] --> md
  classDef bad fill:#fcd5d5,stroke:#b91c1c,color:#111
  class sf,se bad
```

Loading goes `SpecModel::from_json` (step 1, `spec_load/model/`) → `SpecModel::compile`
(`Spec::build`, steps 2 and 3, `spec_load/build.rs`); `Spec::from_json` does both:

1. The whole spec is read once as its `SpecModel` through `serde_path_to_error` over the strict
   deserializer of `spec_load/strict/`, the top level included. Each object's `spec_object!`
   declaration (`spec_load/model/declare.rs`) emits a model that refuses an unknown key and a
   missing required one. The first value it refuses, in key order, is `SpecError::Format`. Its
   text names the failing key by its path from the root: keys joined by `.`, a key holding `.`,
   `/`, `#` or whitespace quoted, `.` for the root itself, as in
   `spec: at version.element: invalid type: string "8", expected usize`. `Pick`
   (`vocabulary/pick.rs`) reads through its own visitor.
2. `build.rs` runs its `STEPS` in order over that model, one per section or structural check:
   - the copy plan (`build_copies.rs`): a loop whose `parent` lists several loops becomes one copy
     per parent copy, with its subtree, under the same name (`Spec::copies` finds the copies of a
     name from any of them);
   - the loops (`build_loops.rs`: keys, parent, trigger with its code lists, control, `under`);
   - the segments (`segments.rs`);
   - the hierarchy of each segment that declares one (`hierarchy.rs`);
   - the blocks (`blocks.rs`), against the segments;
   - the occurrences (`build_occurrences.rs`), each checked against the block it names;
   - the occurrence index (the schema's `spec/occurrence_index.rs`);
   - the version, then trigger ambiguity;
   - the tables (`compile.rs`, with `columns.rs`, `column_occurrence.rs` and `phi.rs`);
   - the names of the loops that would take an automatic table (`derive.rs`);
   - the place of each column (`places.rs`) and the read index built from the places
     (`spec/read_index.rs`);
   - balancing (`balance.rs`);
   - the default table (`default_table.rs`).

   A step that refuses the model returns a `SpecError` that names where in the spec the fault is.
   The reasons it holds (`ControlError`, `VersionError`, `ElementDefError`, `SyntaxRuleError`,
   `OccurrenceError`, `BlockError`, `TableDefError`, `BalanceError`) are loading types too.
3. The result is the schema: index-based definitions, so the engine compares indices, never
   strings.

`SpecModel::from_json` reads a spec as typed data: one strict read of the whole spec, since a serde
read of a model checks only its shape and its position keys. `SpecModel::compile` checks the rest.
A model writes no default and no `null`.

`LoadedSpec` (`spec_load/loaded.rs`) keeps the model beside the spec compiled from it.
`LoadedSpec::merge_patch` (`spec_load/patch.rs`) applies a patch to the model's canonical JSON,
reads it back and compiles it again, so a patched spec goes through the same checks as a new one.
A compiled `Spec` keeps no JSON: patching, writing back and the model live in the loading layer.

The automatic tables are not a compile step. Whoever asks for every table (`TableSet::All`) hands
the spec the loader's derivation (`Derivation`, `spec_load/every.rs`), and the spec derives them
once, in `derive.rs`, the first time and keeps them with the read index of their columns. A reading
of the declared set derives nothing. A spec that cannot derive them (a declared table named like an
automatic one, two names derived twice) gives an `AutomaticTablesError` (`spec/automatic.rs`).

The built-ins keep their stack and their spec, compiled when first read
(`spec_load/builtin.rs`). The stack's spec bodies are merged by value in order and read
once, without the header, ownership and narrowing checks of `Stack::compose_checked`.

`the_lean_read_equals_the_checked_composition` (`spec_load/tests/builtin.rs`) proves both give the
same model. `Builtin::model` reads the model on demand and `Builtin::loaded` keeps it beside the
spec.

Most JSON keys keep their name in code (`TableDef::loops`, `LoopDef::end`). A table's `ref`
becomes `TableDef::reference`, the name child rows use to point at it. Comments, helpers and a
few error types use two more words: a table's `loops` are its **anchor** loops,
and a loop's `end` segment is its **closer**.

Every key is listed in [the spec keys reference](docs/customize/spec.md#spec-keys-reference).

## Where to change what

| I want to… | Start in | Then |
|---|---|---|
| Add a column to a built-in table | `tables.<table>.columns` in `crates/oxedi_core/specs/oxedi/views/005010/835/X221A1.json` | `UPDATE_GOLDEN=1 cargo test -p oxedi_core --test project_golden`, review the diff; document it in `docs/reference/tables.md` |
| Add a key to the spec format | a row in the object's `spec_object!` declaration in `spec_load/model/` | [The checklist below](#add-a-key-to-the-spec-format) |
| Add or change a shipped package | its file under `crates/oxedi_core/specs/` (the path of its id), which embeds it; a new guide is a built-in once its file is there | the ids and the order in `spec_load/tests/builtin.rs`; `THIRD_PARTY_NOTICES` (at the repository root); its kit under `tests/kits/`; `UPDATE_GOLDEN=1 cargo test -p oxedi_core --test spec_golden` and read the diff |
| Put a caller's envelope field on another element | the loop's `control.fields` in `crates/oxedi_core/specs/oxedi/envelope/005010.json`, or a patch package | `UPDATE_GOLDEN=1 cargo test -p oxedi_core --test spec_golden` and read the diff; `write/tests/envelope.rs` |
| Add a caller's envelope field | `EnvelopeField` and its word (`spec/envelope_fields.rs`), and `Envelope` (`write/envelope.rs`) | the field in Python's `Envelope` (`crates/oxedi_py/src/write.rs`) and the `COPY` options (`crates/oxedi_duckdb/src/copy/options.rs`); the `fields` row of `docs/customize/spec.md`; `make stubs` |
| Change where the interchange header holds its delimiters or version | `HeaderPositions::ISA` and `ISA_ID` (`delimiters/header.rs`), read before any spec is chosen | `delimiters/` tests and `write/tests/envelope.rs`; the reader and the writer both take it from there |
| Change what a stack refuses or lists | `spec_load/package/` (`stack.rs` roles, `owners.rs`, `narrow.rs`, `compose.rs`) | An error in `spec_load/package/error.rs` (its text in `problem/load/package.rs`) with its `Display` test in `spec_load/package/tests/`; `validate/tests.rs` |
| Change how a message names an element, a set of conditions or a list of names, or quotes file bytes or a key | `message/mod.rs` | `message/tests.rs`; the `Display` tests of the messages that use it |
| Add a diagnostic rule | `diagnostic/rule.rs` (`Rule` variant, `level`, `kind`, and `segment_id` when the rule is about one segment's elements, so its datum can be masked) and `problem/diagnostic/rule.rs` (message, written over the pieces of `problem/diagnostic/text.rs` and `message/`) | Raise it in `check/` (structure) or `project/check.rs` (elements); a full-text `Display` test in `diagnostic/tests.rs` |
| Change an element check | `project/check.rs` | `cargo test -p oxedi_core --lib project::`, then both golden suites |
| Change where a column reads or is written | `spec_load/places.rs` (`place_columns`: target, type, loops, occurrence) and `LoopDef::place_of` in `spec/places.rs` | `spec/read_index.rs` for what reading needs per segment; `write/build.rs` and `write/codes.rs` for writing; `spec_load/tests/places.rs` and `write/tests/places.rs` (`the_writer_writes_every_column_where_the_reader_reads_it`); `UPDATE_GOLDEN=1 cargo test -p oxedi_core --test spec_golden`, then read the diff |
| Change how loops are recognized | `engine/mod.rs` | `cargo test -p oxedi_core --test engine_golden` and `--test engine_invariants` |
| Change what a caller's value may become on write (integers, decimals, dates, times) | `value/convert.rs` (`ConvertError`, its text in `problem/value.rs`), `value/unit.rs` (`TimeUnit`), `value/calendar.rs` | Bindings call it and add no rule of their own; test in `value/tests/` |
| Add a value type | `ElementType` in `value/element_type.rs`; `ColumnType` in `value/column_type.rs`; `ColumnData` and `render` in `column/mod.rs`; a parser in `value/parse.rs`; its text, displayed and as an element, in `value/format.rs` | Core writer in `write/render.rs` and `write/data.rs`; DuckDB `types/`, `scan/write.rs` and `copy/`; Python `arrow.rs`, `import.rs` and `native.rs` |
| Refuse a spec the writer cannot write | `write/refusal.rs` (`Refusal`, `LoopWriter`), its text and `remedy` in `problem/write/refusal.rs` | Raise it where the plan is built (`write/build.rs`, `write/codes.rs`, `write/place.rs`, `write/required.rs` for the three `Required*WithoutSource` and, through `write/syntax.rs`, `SyntaxRuleWithoutSource`, `write/segments.rs` for `DuplicateSource` and `PickNotContiguous`); `Display` test in `write/tests/display.rs` |
| Give a new problem family its shape | `problem/shape/` (`Problem`, `Place`, `Detail`; one file per family) | Implement `Problem` for the family in its own file: `kind` is the variant's name, `place` the most specific place its fields name. |
| Change a message's wording | its family's file in `problem/` (`diagnostic/`, `write/`, `load/`, `spec.rs`, `syntax.rs`, `text.rs`, `value.rs`, `lookup.rs`, `validate.rs`, `conformance.rs`) | its full-text `Display` test; a line in `CHANGELOG.md`, since a text is a break |
| Report a new problem in written tables | `write/finding.rs` (`Finding`), its text in `problem/write/finding.rs` | Raise it where the writer meets it (`write/nest.rs` for references, `write/emit.rs` and `write/cells.rs` while writing); test in `tests/write_findings.rs` |
| Change patient-data masking | `mask/` (tokens, dates, the columns a mask lists to show and to hide), `vocabulary/` (`Phi`, `DateMode`), `project/mask.rs` (columns and datums), `project/parties.rs` (parties, by the block's patient flags) | `spec_load/phi.rs` for the flags; `tests/mask.rs` |
| Add or change a Python attribute | the file in `crates/oxedi_py/src/` with `#[pyclass(name = "X")]` (files are by topic: `Result` is in `parse.rs`), plus `python/oxedi/` when a Python wrapper is involved | `make stubs`, `make stubtest`, a test in `crates/oxedi_py/tests/` |
| Add an option a binding passes to a read | `api/` (`choice.rs`, `read.rs`, `batches.rs`): a typed value with its default | Each binding's parameter (Python a per-parameter choice class in `crates/oxedi_py/src/auto.rs`, DuckDB a named parameter); tests in `api/tests/` |
| Add a `read_x12` parameter | `crates/oxedi_duckdb/src/options/mod.rs` (`packages` is the example of a spec option) | An error in `error/` with its `Display` test; a SQLLogicTest in `crates/oxedi_duckdb/test/sql/` |
| Change the viewer | `ui/src/` (the UI package section of [CONTRIBUTING.md](CONTRIBUTING.md#ui-package-oxediui) maps it) | `make sandbox CMD="make ui-build ui-bundle-check ui-test" TOOLS=viewer` |

Core paths above are relative to `crates/oxedi_core/src/` unless they start with `tests/`
(`crates/oxedi_core/tests/`) or name a crate. The test suites are listed in
[crates/oxedi_core/tests/README.md](crates/oxedi_core/tests/README.md).

### Add a key to the spec format

1. Start with a row in the object's `spec_object!` declaration in `spec_load/model/` (field, model
   type, presence word). For an element, add a field of `ElementModel` plus `ELEMENT_MODEL_KEYS`
   (both in `spec_load/model/segments.rs`, pinned in `spec_load/tests/model.rs`).
2. When the compiled spec keeps the key, add a field on its schema definition in `spec/`
   (`LoopDef` in `spec/loops.rs`, `TableDef` in `spec/tables.rs`, …).
3. Compile it in `spec_load/build.rs` or `spec_load/compile.rs`.
4. Add a new error in `spec_load/error.rs` (`SpecError`), or in `occurrence_error.rs`,
   `table_error.rs` or `balance_error.rs` of `spec_load/` when it is about one of those. Write its
   text in `problem/load/`, with its `Display` test in `spec_load/tests/`.
5. When a built-in uses the key, run `UPDATE_GOLDEN=1 cargo test -p oxedi_core --test spec_golden`
   and read the diff.
6. Add the key to `docs/customize/spec.md`.
7. A closed word implements `Vocabulary` (`vocabulary/`) in `spec_load/vocabulary.rs`.
8. For the layer that owns the key, add a row in `spec_load/package/owners.rs` (pinned in
   `spec_load/package/tests/owners.rs`). For how a package may change it, add a facet in
   `spec_load/package/narrow.rs`.
9. Raise `PackageHeader::FORMAT` (`spec_load/package/header.rs`) when the key is optional and new.
10. Add the key to `docs/customize/packages.md`.

## Bindings side by side

The same concept, named in each binding. The Rust files are under `crates/oxedi_py/src/` and
`crates/oxedi_duckdb/src/`.

| Concept (core) | Python (`oxedi`) | DuckDB (SQL) |
|---|---|---|
| Read a file (`api::read`, `ReadOptions`, then `api::check_transaction`) | `oxedi.parse(data)`, `oxedi.parse_file(path)` → `Result` (`parse.rs`) | `read_x12(path)`, the table named by `table_name :=` or else the spec's default table (`api::default_table`: the declared one, else the transaction loop's automatic table; `function/`, `scan/`) |
| Read in batches (`api::Batches`, `BatchBy`) | `oxedi.stream(data, by=ByAuto.INNERMOST_ENVELOPE)` (`stream.rs`) | one file at a time (`scan/`) |
| Choose the spec (`SpecChoice`, `api::builtin(Identity)`) | `spec=SpecAuto.FROM_FILE` or a `Spec`: `Spec.builtin(Version.V4010)`, `Spec.builtin(guide="X091A1")`, `Spec.from_json`, `Spec.patch`; `Spec.from_packages(top, pool)`, `Spec.builtin_packages()` (`spec.rs`, `auto.rs`) | `version := '4010'`, `guide := 'X091A1'` (`builtins/`, `SpecSchema`), `packages := [...]` (`packages/`) |
| Check a stack, run a kit (`api::validate`, `api::run_kit`) | `oxedi.validate_stack(top, pool)` → `Valid` or `Invalid` (`validate.rs`); `oxedi.run_kit`, `oxedi.kit_files` (`kit.rs`) | `packages :=` is checked by `api::validate` (`packages/`) |
| Adapters to an external validator (`Rule::External`, `mask_diagnostics`, `loop_paths`) | `Diagnostic.external`, `Mask.diagnostics`, `Document.loop_paths`, `oxedi.parse_document` (`diagnostic.rs`, `mask.rs`, `document.rs`, `parse.rs`) | — |
| Read one table alone (`TableSource`) | `oxedi.read_table(data, table_name)` → `Table` (`read_table.rs`) | `read_x12(path, table_name := ...)` (`function/shape.rs`, `scan/load.rs`) |
| Tables (`Tables`, `Table`) | `Result.tables`, `Table.to_polars()` (`tables.rs`, `arrow.rs`) | the rows of `table_name` (`scan/`, `types/`); `table_name := '*'`, one row per file holding every table (`scan/every.rs`) |
| Automatic tables (`TableSet`, `api::read_with`) | `tables=TableSet.ALL` of `oxedi.parse` and `oxedi.stream`; `Spec.tables(which=...)`, `Spec.schema(which=...)` (`tables.rs`) | — |
| Table schema (`spec_schema`, `spec/schema.rs`) | `Spec.schema()` | `oxedi_schema()` (`oxedi_schema/`) |
| Loops and their triggers (`Spec::loops`, `LoopDef::trigger`) | `Spec.loops()`, `Spec.trigger_segment(name)`, `Spec.tables()` (`spec.rs`), `Spec.envelope()` → `EnvelopeLoop` (`envelope_loop.rs`) | — |
| Column source (`TableDef::column`, `ColumnSource`, `Repeat::holds`) | `Spec.column_source(table, column)` → `ElementSource`; `Spec.element_sources(table)`, `Spec.group_sources(table)` → `GroupSource` (`element_source.rs`) | — |
| Diagnostics (`Diagnostic`) | `Result.diagnostics`, `Diagnostic.kind`, `.rule`, `.datum`, `Diagnostic.external` (`diagnostic.rs`) | `table_name := 'diagnostics'` (`diagnostics/`, reading `Problem`) |
| Segments (`Document`, `Segment`) | `Result.document[i]`, `Segment.element(position, component)`, `Segment.has(...)` over `Segment::component` (`document.rs`); `oxedi.read_table(data, 'segments')` and `'elements'`, with `segment_range=SegmentRange(first, count)` (`read_table.rs`) | `table_name := 'segments'` and `'elements'`, with `segment_range :=` for chosen segments (`function/shape.rs`, `scan/`, `options/segment_range.rs`) |
| Facts about the file (`file_table`, `file_columns`) | `oxedi.read_table(data, 'file')` (`read_table.rs`) | `table_name := 'file'` (`function/shape.rs`, `scan/`) |
| Delimiters (`Delimiters`, `DelimiterChoice`) | `Delimiters`; `delimiters=DelimitersAuto.FROM_HEADER` of `oxedi.parse` and `oxedi.stream`; `Document.delimiters` | `delimiters :=` (`options/`); the delimiter columns of `file` |
| Mask patient data (`Mask`) | `oxedi.Mask(key, dates=DateMode.YEAR)` (`mask.rs`) | `mask_key :=`, `mask_dates :=` (`options/`) |
| Write (`api::write`, `Envelope`, `GroupCode`) | `oxedi.write(tables, envelope, spec=TablesAuto.FROM_TABLES)`; `Envelope` with `GroupAuto.FROM_INTERCHANGE` and `Envelope.DEFAULT_DELIMITERS` (`write.rs`, `import.rs`, `python/oxedi/_write.py`) | `COPY … TO 'out.835' (FORMAT x12, …)` (`copy/`) |
| Writer findings (`Finding`) | `WriteFinding`, `WriteError` (`write.rs`, reading `Problem`) | the `COPY` fails with the findings |

Every binding delegates to the core and reaches it through the door only (the rule is in
[CONTRIBUTING.md](CONTRIBUTING.md#code-conventions)). The only logic a binding owns is converting
values (to Arrow, DuckDB types or JSON) and reporting errors in its own terms.

## Rules a change must keep

Every rule, with an example of each, is in [CONTRIBUTING.md](CONTRIBUTING.md#code-conventions).
Those that guard this map are: lossless input, no panics on input, errors that explain themselves,
a problem's text only in `problem/`, the structure as data, a sans-IO core, comments that explain
the implementation, and a rename that moves the map too.

A change that renames a public core item
or moves a module updates this file and `crates/oxedi_core/tests/public_paths.rs` in the same
commit.

## Glossary

Internal words used in the code. X12 and payment terms for users are in
[the user glossary](docs/reference/glossary.md).

### X12 terms

| Term | Meaning in the code |
|---|---|
| interchange / group / transaction | The `ISA…IEA`, `GS…GE` and `ST…SE` envelopes; loops `interchange`, `group`, `transaction` in the spec. |
| segment | One record: `Segment` (id, elements, `raw` bytes, index). In a `Diagnostic`, `segment` is the segment's **index**. |
| element / component | 1-based positions inside a segment / inside a composite element: `CLP01`, `SVC01-2`. |
| repetition | An element repeated with the repetition separator (ISA11 in 5010). |
| delimiters (`delims`) | Element, component, segment terminator, and the optional repetition and release bytes; read from the ISA. `delims` is the usual short form in code. |
| header positions | The interchange header's places the syntax fixes (`HeaderPositions`): repetition 11, version 12, component 16; read before any spec is chosen, written by the writer on the top envelope trigger (`delimiters/header.rs`). |
| loop | A group of segments that repeats, named by the implementation guide (`2100`). |
| trivia | Bytes between segments (line breaks, a byte order mark), kept in the next segment's `raw` (`trivia/`). |

### Project terms

| Term | Meaning | Where |
|---|---|---|
| frame | The byte range of one segment, found knowing only the segment terminator and the release byte (`SegmentEnd`). | `frame/` |
| document | The whole input plus one span per segment; segments parsed on demand. | `document/` |
| spec | The JSON description of loops, segments, tables and balancing, loaded into index-based definitions. | `spec/`, `spec_load/`, `specs/` |
| schema / loading | The two layers of a spec: the schema (`spec`) is the compiled definitions every reader and the writer use; loading (`spec_load`) reads, checks, patches and compiles the JSON into them, and the schema never uses it. A **table schema** (`TableSchema`) is the columns of one table, part of the schema. | `spec/`, `spec_load/` |
| spec model | The spec as typed data a program builds and writes, shared with the loader. | `spec_load/model/` |
| loaded spec | A spec's model beside the spec compiled from it. | `spec_load/loaded.rs` |
| patch | An RFC 7386 JSON Merge Patch over a spec; a patch package is one under a header with the `patch` layer. | `spec_load/patch.rs` |
| package | One JSON file: a header (`format`, `id`, `layers`, `bases`) around a spec of the layers it holds. | `spec_load/package/` |
| layer | One level of a vocabulary, in order: envelope, dictionary, blocks, transaction-set, guide, views, patch (`Layer`); a package declares the ones it holds (`Layers`). | `spec_load/package/layer.rs` |
| role: narrows / edition / patch | How a package relates to its bases (`Role`): a package that only narrows (makes stricter) may add and tighten; an edition repeats a layer of its lineage and a patch holds the patch layer, and both may change anything, listed as `Change` values. | `spec_load/package/stack.rs`, `narrow.rs` |
| kit | A conformance kit: a manifest (`Kit`) naming inputs and the tables and diagnostics each must give, read strictly; `conformance` runs it. | `spec_load/kit/`, `conformance/` |
| built-in | The shipped 5010 stack (six packages, one per layer), the 4010 stack (three editions over it), the 837P (a transaction set, a guide and its views over the 5010 envelope, dictionary and blocks) and the generated guides with no views, chosen by `SpecChoice::Declared` (the registry's `Builtin::select`) from `GS08`; the registry is `Builtin::all`, keyed by the top package's id, each entry with a typed `Version`. | `spec_load/builtin.rs`, `spec/version.rs` |
| api door | The module a binding imports from, and only that (`oxedi_core::api`); it owns the options and their defaults. | `api/` |
| choice | A read or batch option whose default is a typed value, not an absence (`SpecChoice`, `DelimiterChoice`, `SegmentChoice`, `BatchBy`). | `api/choice.rs`, `api/batches.rs` |
| classification | What a mask does with each column of the schema of a spec's tables (`clear`, `masked` as a kind, or `by_row`) and who decided it, read from the classes the mask reads (`ColumnClass`). | `api/classification.rs` |
| file table | The one-row table of the spec version, transaction set, size and delimiters of a file read; the core builds it and a binding asks for it by name (`FILE_TABLE`). | `api/file.rs` |
| table source | A table read alone, with what it takes (`TableSource`): the one rule both bindings share for which names are tables, which take a range of segments and which check the transaction set. | `api/source.rs`, `spec/reserved.rs`, `process/mod.rs` |
| reserved table | A table name a binding gives a meaning of its own (`ReservedTable`: `diagnostics`, `file`, `segments`, `elements` and `*`); a spec that would produce a table of that name, written or derived from a loop, does not load. `FILE_TABLE`, `SEGMENTS_TABLE`, `ELEMENTS_TABLE` and `EVERY_TABLE` come from it. | `spec/reserved.rs`, `spec_load/compile.rs`, `spec_load/derive.rs` |
| identity | A transaction set and a version (`Identity`): how a binding names a built-in. | `api/identity.rs` |
| given stack | The package files a SQL caller names with `packages :=`, read with DuckDB's file system and composed by the core. | `crates/oxedi_duckdb/src/packages/` |
| trigger | The segment, and the element conditions, that open a loop; a condition is one code or a list of codes any of which opens it (`Trigger::choices`). | `spec/loops.rs` |
| loop copy | A loop under several parents (a `parent` list) compiles to one loop under each copy of each parent, its subtree copied with it, every copy keeping the name; `Spec::copies` gives a name's copies, and ordinals count per name across them. | `spec_load/build_copies.rs`, `spec/` |
| occurrence | A named segment slot of a loop: position, usage, maximum repeat, qualifier, element entries (usage, lengths, codes). The JSON key is `occurrences`. | `spec/occurrences.rs` |
| end / closer, opener | A loop's end segment (JSON `end`). For control checks, the trigger (opener) and end (closer) segments whose control numbers must match. | `spec/loops.rs` (`Control`) |
| event | What the engine emits per segment: loop opened or closed, segment captured, unmatched or empty; each names its instance. | `engine/` (`Event`) |
| held / captured | A segment an open loop's occurrences allow / the event saying an open loop took it. | `engine/` |
| unmatched | A segment no open loop holds and no trigger opens; kept, and reported as `UnknownSegment`. | `engine/`, `diagnostic/rule.rs` |
| implicit loop | A loop opened without its trigger, to hold a descendant. | `Rule::ImplicitLoop` |
| hierarchical level | A loop whose trigger segment declares a `hierarchy` (the X12 `HL`): its id counts up from 1 within the nearest enclosing loop that is not a level, and its parent pointer names the level it opens under; its child code, when declared, says whether levels sit under it. | `spec/elements.rs` (`Hierarchy`), `check/hierarchy.rs`, `write/hierarchy.rs` |
| block | The segments that carry one idea, where each concept sits in each, the segment of its extra ids and the codes it reads; checked against the spec's segments when it loads (`BlockDef`). | `spec/blocks.rs`, `spec_load/blocks.rs` |
| loop tree | The tree of loop instances built from events; node 0 is the root. | `tree/` |
| instance / ordinal | One occurrence of a loop in the file, numbered by the engine in opening order (`InstanceId`) / its 1-based number among the occurrences of that loop (`ordinal_in_stream`, the `2` of `2100#2`). | `engine/` (`Instance`), `LoopRef` |
| edges table | One row for each loop instance that has a parent: its loop and ordinal, its parent's, and the kind of link (`nesting`). The interchange is the root and has no row. The projector builds it; the writer accepts and checks one. | `project/`, `write/` |
| automatic table | A table the core derives from the spec's loops and occurrences, with every element of the file in a column: one per loop that repeats (the loops that appear at most once are flattened into it) and one per segment that repeats inside a loop (`TableKind::Automatic`). Derived the first time something asks for `TableSet::All`. | `spec_load/derive.rs`, `spec/automatic.rs` |
| parties table | One row for each segment an occurrence marks with the `party` block: where it sits, its entity code and role, and its name, id qualifier, id kind and id. A mask hides the name and the id by the block's patient flags. `party_ids` lists the ids apart. | `project/parties.rs`, `spec/parties.rs` |
| table set | Which tables a reading fills (`TableSet`): `Declared` is the declared tables and `edges`, `All` adds the automatic tables, then `parties` and `party_ids` when the spec marks an occurrence with the `party` block (one row per party segment, filled by the projector). | `spec/tables.rs` |
| derivation | The loader's function that derives the automatic tables (`Derivation`), which whoever asks for every table hands the spec. | `spec/automatic.rs`, `spec_load/every.rs` |
| automatic tables error | Why the automatic tables cannot be derived (`AutomaticTablesError`): a declared table, an automatic table or a column named twice. | `spec/automatic.rs` |
| projection / projector | Filling the spec's tables from the event stream through the read index, with element checks. | `project/` |
| place | Where one declared column reads, compiled once with the spec (`ColumnPlace`): its target, type, the loops it reads and in each the occurrence (`OccurrencePlace`: named, chosen by its segment and where, or unplaced with the reason). The reader reads it and the writer writes it. | `spec/places.rs`, `spec_load/places.rs` |
| read index | Per loop and segment id, what reading a file needs from the places: the tables a loop anchors, the values that start over, the elements some column reads and the columns each captured segment feeds (`Watcher`). | `spec/read_index.rs` |
| anchor | The loop or loops (JSON `tables.*.loops`) or the segment (JSON `segment`) a table takes one row per. | `project/`, `spec/tables.rs` |
| ref / reference column | The column a child row uses to point at its parent table's row. | `spec/tables.rs` |
| table / column / cell | Arrow-shaped output (`Table`, `ColumnData`, `Bitmap`); a cell is one value. | `column/` |
| nested type | The type of a list or a struct over the core's column types (`NestedType`), as Arrow types its list and struct arrays: the `*` table's one column has one, and so may a column of a table, whose cells are then a `ListCell` or a `StructCell`. | `column/nested/` |
| diagnostic | A reading problem as data: `rule`, SNIP `level`, `segment`, `element`, `component`, `path`, `datum`; a binding reads them through `Problem` (`place`, `detail`). | `diagnostic/` |
| rule | The check that failed, with the values its message needs (`Rule`). | `diagnostic/rule.rs` |
| SNIP level | The industry level of a check; oxedi reports 1 (integrity: envelopes, structure), 2 (requirements: elements) and 3 (balancing). `SnipLevel`. | `diagnostic/` |
| datum | The offending value exactly as written in the file. | `Diagnostic::datum` |
| path | The open loops at the diagnostic, outermost first, each with its ordinal. | `Diagnostic::path` |
| origin | Which validator produced a diagnostic (`oxedi`, or for example `pyx12`). | `Rule::External` |
| balancing | Amounts that must add up inside a loop instance (charge − payment = adjustments). | `spec/balance_rule.rs`, `spec_load/balance.rs`, `check/balance.rs` |
| vocabulary | The closed words a typed value is written as (`Vocabulary`), one table each; `Phi`, `Classified`, `DateMode` and `Pick` live with the trait. | `vocabulary/`, `spec_load/vocabulary.rs` |
| PHI / mask / phi seed | Patient-data columns flagged in the spec (`Phi`); a keyed digest replaces them; the seed column keys the date shift. User docs say "patient data". | `vocabulary/` (`Phi`), `mask/`, `spec_load/phi.rs`, `project/mask.rs` |
| written tables | The tables one write reads (`WrittenTables`): the declared ones or the automatic ones, by the names given. | `write/written.rs` |
| write plan | Where each written loop instance and element value comes from; built from the columns' places at the start of each write. | `write/plan.rs`, `write/build.rs` |
| problem | What every error, diagnostic, finding or refusal is: a `kind`, a `place` and a text, and for some families a `detail` (`Problem`). | `problem/shape/` |
| problem place | Where a problem points (`Place`): a file position (`FilePosition`), a spec entry (`SpecPlace`), a cell, an envelope field, a package, a kit, or nowhere. | `problem/shape/` |
| refusal | Why a **spec** cannot be written (`Refusal`, collected in `PlanError`). | `write/refusal.rs` |
| finding | Something wrong in the **tables or the written file** (`Finding`); strict writing turns findings into `WriteError::Findings`. | `write/finding.rs` |
| value origin | The cell, row or envelope field a written value came from (`ValueOrigin`). | `write/finding.rs` |
| envelope field | A caller's field (`EnvelopeField`) an envelope loop's `control.fields` places on an element of its trigger; the writer reads it. | `spec/envelope_fields.rs` |
| envelope (writer) | The caller's sender, receiver, date, time, control number and delimiters (`Envelope`). | `write/envelope.rs` |
| conformance | Compares what a spec gives for a file with what a conformance kit expects: `run_kit` runs a kit, which names the stack's top package, over bytes the caller read and reports per case (the first fault ends a case), `render` writes an output as an expected file holds it, and `first_difference` says where two texts first differ. For tools that check specs; the browser module never links it. | `conformance/` |
| validator | Answers whether a stack of package texts loads (`Validation`): yes, with the packages, the changes of its editions and patches and what it can do, or no, with the error that names the package, the key and the value. It decides nothing itself: it reads with the loader's own checks, writes when `WritePlan::new` builds (its refusals, each with `Refusal::remedy`, are the reasons) and masks when `Spec::masks_anything`. For tools that check packages; the browser module and the built-ins' run-time path never link it. | `validate/` |
| processor / output | One pass feeding each segment to engine, checker and projector; `Output` is one step's events and diagnostics. | `process/` |
| `ConvertError`, `TimeUnit`, `ElementType`, `TypeCodeError`, `ColumnType`, `Parsed`, `rescale`, `days_from_civil` | The value types (the element type a spec declares, its code and classification, the column type it becomes, the value a text parses to as that type), the write-side conversion rules and the calendar every binding shares. | `value/` |
| `IsaError::datum`, `IsaError::skipped`, `IsaError::ISA_LEN` | The bytes an unreadable ISA is about, how many bytes precede it, and the most a truncated one keeps; Python's pyx12 adapter and the DuckDB `diagnostics` table share them. | `delimiters/` |
| `parse_dt`, `parse_n`, `parse_r`, `parse_tm` | Parsers named after the X12 data types DT, N, R and TM. | `value/parse.rs` |
| `LengthRange` | The lengths an element allows, the check against them and the text a message spells them as (`2 to 5`, `at least 2`, `at most 5`, `any length`). | `value/length.rs` |
| `decimal_display`, `date_display`, `time_display`; `decimal_element`, `date_element`, `time_element`, `ElementTextError` | Decimals, dates and times as text: the display form tables and messages show (`12.50`, `2024-02-29`, `01:01:01`), and the element form the writer emits (`12.5`, `20240229`, `010101`) or why an element cannot hold the value. | `value/format.rs` |
| fixture / sample / golden | Synthetic test file / anonymized real file / generated expected output. | `crates/oxedi_core/tests/` |
