# Roadmap

What oxedi is working on, why, and where help is welcome. Nothing here is a promise or a date:
plans change with what people need. Work that anyone can take is a GitHub issue: issues labelled
[good first issue](https://github.com/javillegasna/oxedi/labels/good%20first%20issue) have a
Pointers section with where the code lives and which test pins it. Comment on an issue before
starting, so two people do not take the same piece. The
[contributor guide](https://github.com/javillegasna/oxedi/blob/master/CONTRIBUTING.md) says how
to build, test and send a change.

## Done: a solid base for more transaction sets

oxedi reads and writes the 835 and the 837P, and their structure comes from specs that are plain
data. The code underneath was simplified so that a new transaction set is a new spec, not new code.
The 837P is the first one added that way.

- **Thin bindings** (done). Python and DuckDB, which the browser viewer runs, no longer repeat rules that
  belong in the Rust core: converting values before writing, picking the spec version of a file,
  turning diagnostics into rows and choosing a masked or unmasked run each live in the core once.
- **One home for X12 values and a typed spec** (done). Element types, number and date parsing
  live in one place, and the spec is a typed model code can build and write back as JSON.
- **Loop instances owned by the parser** (done). The structure checker and the table projector
  read the loop instances the parser tracks instead of tracking their own.
- **A vocabulary in layers** (done). The 835 is now a stack of packages: an envelope, a
  dictionary, a transaction set, an implementation guide and views; a guide sets usage, lengths
  and codes per occurrence. See [Packages and layers](customize/packages.md).
- **One description for reading and writing** (done). Each column's place is worked out once,
  when the spec loads, and both reading and writing take it from there.
- **The envelope as a base package** (done). Which envelope element carries the sender,
  receiver, date and time is data in the envelope package, and the package format is stable.
- **One shape for every problem** (done). Every error, diagnostic, finding and refusal is written in
  one place and has the same parts: what kind it is, where it points and its text; the bindings
  read those parts from the core.
- **One door for the bindings** (done). Python and DuckDB reach the core
  through one module that owns every option and its default; Python's defaults are typed
  values instead of `None`, and SQL reads and writes a stack of package files you give
  (`packages :=`).

## Specs for other X12 transaction sets

Writing a spec by hand takes hundreds of lines, while the open source
[pyx12](https://github.com/azoner/pyx12) project already maps the 270/271, 276/277, 820, 834, 837
and 999. The packages of every set but the 835 are generated from its pyx12 map, and every spec gets
automatic tables (one per loop, one per repeating segment), so a further guide is a generated
pair of packages, not new code. Open an issue to say which one you need.

## Available now

- **Read an 837I, a 4010 837, or a 270, 271, 276, 277, 820, 834 or 999**: each declares its guide in `GS08` and reads with its own
  built-in into the automatic tables. See [the built-in guides](customize/packages.md#guides-with-automatic-tables-only).
- **Write an 837P** from the automatic tables a reading gives, changed or not. See
  [Writing](python/writing.md#write-an-837p).
- **Match the claims of an 837P with the payments of an 835** by the claim's own number. See
  [Match claims with their payments](recipes/claims-and-payments.md).
- **A mask can show and hide chosen columns**, and a reading says which masked ones it showed. See
  [Sharing data without patient information](python/without-patient-data.md#choose-what-a-mask-shows-and-hides).
- **A reading gives the parties of an 835 or 837P**: with `tables=oxedi.TableSet.ALL` or by name, the
  `parties` table has each party's role, name and id, hidden under a mask unless the block says
  they are not the patient's. See [Tables and columns](reference/tables.md#the-parties-table).
- **Every reading has an `edges` table** that relates each loop instance to its parent, and rows
  are numbered by their loop's ordinal. See [Tables and columns](reference/tables.md#edges).
- **Hierarchical (HL) ids and parent pointers are checked against the nesting.** A spec declares
  which elements are a level's id and parent; the 837P does. See
  [Diagnostics](python/diagnostics.md).
- **Read an 837P**: a file declaring `005010X222A1` reads with its own built-in, generated from
  pyx12's map, into loops, diagnostics and the automatic tables below.
- **Read an 837P in SQL**: `read_x12(…, transaction := '837')` reads its claims, service lines and
  parties in DuckDB. See [Reading with SQL](duckdb/reading.md#read-an-837p).
- **Every spec has automatic tables** with every element of the file, and an 837P reads into them
  with `tables=oxedi.TableSet.ALL`: `2300` holds its claims and `2400` its service lines. A mask
  hides every value in them but what a party's block says is not the patient's. See
  [Reading](python/reading.md#read-every-element-automatic-tables).
- **Syntax rules between elements**: a spec declares the five X12 kinds (paired, required,
  exclusion, conditional and list conditional) per segment. Reading reports a broken rule as a
  diagnostic, and writing refuses a spec that cannot keep one. The 835 declares its own. See
  [The spec](customize/spec.md#segmentsidsyntax).
- **Read an 835** from Python into payments, claims, service lines, adjustments and provider
  adjustments, as tables for Polars, pandas, pyarrow or DuckDB. Every byte of the file is kept,
  and problems come back as diagnostics instead of errors. See [Reading](python/reading.md).
- **Write an 835** from those same tables, with control numbers, counts and balancing checked
  before anything is written. See [Writing](python/writing.md).
- **Use SQL** with the DuckDB extension: read files, folders, globs or cloud storage with
  `read_x12`, and write an 835 with `COPY`. See [DuckDB](duckdb/index.md).
- **Read and write with your own packages in SQL**: give `packages` to `read_x12`,
  `oxedi_schema` or `COPY`. See [Reading with SQL](duckdb/reading.md).
- **Validate with pyx12** and get its findings in the same shape as oxedi's own. See
  [Validating with pyx12](python/pyx12.md).
- **Adapt to your payers** by changing the spec. See [The spec](customize/spec.md).
- **Write your own vocabulary as packages**, in a stable format, on the built-in layers, check it with
  `oxedi.validate_stack` (what it can read, write and mask, and what it changes) and run its
  conformance kit with `oxedi.run_kit`. See [Packages and layers](customize/packages.md).
- **Try it in your browser.** Drop a file of any built-in guide on the viewer of
  [Try it in your browser](start/viewer.md); the file is read in the browser.
- **Hide patient data** with keyed tokens and coarser dates, in Python, in the viewer and in
  DuckDB (extension 0.3.0 or later). See
  [Sharing data without patient information](python/without-patient-data.md).
- **Move from edi-835-parser** without rewriting your code. See
  [Migrating from edi-835-parser](migrating-from-edi-835-parser.md).

## Being considered

- **Ask an AI assistant about your remittances**: a local tool server that answers questions
  such as totals by payer or denied claims, over a file, a folder or cloud storage, with patient
  fields masked by default.
- **Other languages** beyond Python and DuckDB, such as a JavaScript package or a C library,
  when someone needs them.
