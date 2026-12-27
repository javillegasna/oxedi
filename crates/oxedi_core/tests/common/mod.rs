#![allow(dead_code)] // each test binary compiles this module; not all use every helper
//! Shared helpers for integration tests. Lives in `tests/common/mod.rs` so Cargo
//! treats it as a module (not its own test binary) when included via `mod common;`.

use std::path::{Path, PathBuf};

use oxedi_core::column::{Cell, Table, Tables};
use oxedi_core::conformance::{Line, first_difference};
use oxedi_core::delimiters::Delimiters;
use oxedi_core::document::Document;
use oxedi_core::process::Processor;
use oxedi_core::spec::{Spec, TableKind, TableSet};
use oxedi_core::spec_load::derivation;
use oxedi_core::value::ColumnType;

/// The two large samples, whose goldens keep a summary instead of every line.
pub const SUMMARY_ONLY: &[&str] = &["edi835_test_united.rmt", "edi835_test_versant.RMT"];

/// Absolute path to this crate's `tests/fixtures` directory (synthetic files).
pub fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

/// Absolute path to this crate's `tests/samples` directory (anonymized real files).
pub fn samples_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples")
}

/// Read a fixture file's raw bytes by file name. Panics with a clear message if missing.
///
/// Returns bytes, not a `String`: the core consumes `&[u8]` and real payer files
/// are not guaranteed to be UTF-8. The fixture pipeline must never decode on the way in.
pub fn load_fixture(name: &str) -> Vec<u8> {
    let path = fixtures_dir().join(name);
    std::fs::read(&path)
        .unwrap_or_else(|e| panic!("failed to read fixture {}: {e}", path.display()))
}

/// `bytes` with `segment` written right before the first `before`.
pub fn inserted(mut bytes: Vec<u8>, before: &[u8], segment: &[u8]) -> Vec<u8> {
    let at = bytes.windows(before.len()).position(|at| at == before);
    let at = at.unwrap_or_else(|| panic!("{}", String::from_utf8_lossy(before)));
    bytes.splice(at..at, segment.iter().copied());
    bytes
}

/// Read an anonymized real sample's raw bytes by file name. Panics with a clear
/// message if missing.
pub fn load_sample(name: &str) -> Vec<u8> {
    let path = samples_dir().join(name);
    std::fs::read(&path).unwrap_or_else(|e| panic!("failed to read sample {}: {e}", path.display()))
}

/// The synthetic fixtures that open with an ISA, in the order the goldens list them.
pub const FIXTURES: &[&str] = &[
    "emedny_sample.txt",
    "united_healthcare_legacy_sample.txt",
    "multi_claim_sample.txt",
    "trizetto_sample.rmt",
    "balanced_5010_sample.txt",
    "balanced_4010_sample.txt",
    "edge_cases_5010_sample.txt",
    "edge_cases_4010_sample.txt",
    "masked_findings_5010_sample.txt",
    "masked_findings_4010_sample.txt",
    "payer_technical_contact_4010_sample.txt",
    "syntax_rules_5010.835",
];

/// Absolute path to `tests/fixtures/837p`: the synthetic 837P files, kept
/// apart so that the suites reading every fixture as an 835 do not see them.
pub fn fixtures_837p_dir() -> PathBuf {
    fixtures_dir().join("837p")
}

/// Read an 837P fixture's raw bytes by file name. Panics with a clear message if missing.
pub fn load_fixture_837p(name: &str) -> Vec<u8> {
    load_fixture(&format!("837p/{name}"))
}

/// The synthetic 837P fixtures, in the order the suites list them.
pub const FIXTURES_837P: &[&str] = &[
    "subscriber_claims.837",
    "patient_claims.837",
    "two_subscribers.837",
    "service_lines.837",
    "several_codes.837",
    "two_transactions.837",
    "two_billing_providers.837",
    "claim_repeats.837",
    "other_payers.837",
    "line_repeats.837",
    "line_adjudication.837",
    "two_groups.837",
];

/// The synthetic 837P fixtures that break a rule on purpose, each with its diagnostics in a golden.
pub const FIXTURES_837P_FAULTS: &[&str] = &["hierarchy_faults.837"];

/// The synthetic files of `tests/fixtures/guides`, for guides read into
/// automatic tables only, where the SQL tests need a file on disk.
pub const FIXTURES_GUIDES: &[&str] = &[
    "acknowledgment_5010.999",
    "eligibility_4010.271",
    "status_4010.277",
];

/// The name and bytes of each fixture of `names`, with the delimiters its ISA declares.
fn with_delimiters(
    names: &[&'static str],
) -> Vec<(&'static str, Vec<u8>, oxedi_core::delimiters::Delimiters)> {
    names
        .iter()
        .map(|&name| {
            let bytes = load_fixture_837p(name);
            let delims = oxedi_core::delimiters::Delimiters::from_isa(&bytes)
                .unwrap_or_else(|e| panic!("{name}: {e}"));
            (name, bytes, delims)
        })
        .collect()
}

/// Each clean 837P fixture's name and bytes, with the delimiters its ISA declares.
pub fn fixtures_837p() -> Vec<(&'static str, Vec<u8>, oxedi_core::delimiters::Delimiters)> {
    with_delimiters(FIXTURES_837P)
}

/// Each faulty 837P fixture's name and bytes, with the delimiters its ISA declares.
pub fn fixtures_837p_faults() -> Vec<(&'static str, Vec<u8>, oxedi_core::delimiters::Delimiters)> {
    with_delimiters(FIXTURES_837P_FAULTS)
}

/// Every 837P fixture, clean ones first, for the checks that hold whatever a file says.
pub fn fixtures_837p_all() -> Vec<(&'static str, Vec<u8>, oxedi_core::delimiters::Delimiters)> {
    let mut all = fixtures_837p();
    all.extend(fixtures_837p_faults());
    all
}

/// The spec of the built-in the 837P fixture `name` declares; fails unless
/// that built-in is the 837P's.
pub fn builtin_837p(
    name: &str,
    bytes: &[u8],
    delims: oxedi_core::delimiters::Delimiters,
) -> &'static oxedi_core::spec::Spec {
    let builtin = oxedi_core::spec_load::Builtin::select(
        oxedi_core::tokenizer::Tokenizer::with_delimiters(bytes, delims),
    );
    assert_eq!(
        builtin.id.to_string(),
        "oxedi/views/005010/837/X222A1",
        "{name}: the built-in the file declares"
    );
    &builtin.spec
}

/// The synthetic fixture with no ISA, which takes the delimiters from the caller.
pub const NO_ISA_FIXTURE: &str = "blue_cross_nc_sample.txt";

/// The anonymized real samples.
pub const SAMPLES: &[&str] = &[
    "edi835_test_davisvision.RMT",
    "edi835_test_eyemed.RMT",
    "edi835_test_file.RMT",
    "edi835_test_not_available_claim_id.RMT",
    "edi835_test_united.rmt",
    "edi835_test_versant.RMT",
];

/// Every fixture and sample with the delimiters to tokenize it (the
/// ISA-less fragment gets caller delimiters).
pub fn all_files() -> Vec<(String, Vec<u8>, oxedi_core::delimiters::Delimiters)> {
    let mut files = Vec::new();
    for &name in FIXTURES {
        let bytes = load_fixture(name);
        let delims = oxedi_core::delimiters::Delimiters::from_isa(&bytes).expect(name);
        files.push((name.to_string(), bytes, delims));
    }
    let blue = load_fixture(NO_ISA_FIXTURE);
    files.push((
        NO_ISA_FIXTURE.to_string(),
        blue,
        oxedi_core::delimiters::Delimiters::new(b'*', b':', b'~'),
    ));
    for &name in SAMPLES {
        let bytes = load_sample(name);
        let delims = oxedi_core::delimiters::Delimiters::from_isa(&bytes).expect(name);
        files.push((name.to_string(), bytes, delims));
    }
    files
}

/// The 5010 and 4010 built-in specs, as candidates for [`select`].
pub fn builtins() -> (oxedi_core::spec::Spec, oxedi_core::spec::Spec) {
    (
        oxedi_core::spec::Spec::builtin_835(),
        oxedi_core::spec::Spec::builtin_835_4010(),
    )
}

/// The built-in spec of the version the file declares, 5010 when it
/// declares none of theirs: what a caller that passes no spec gets.
pub fn select<'a>(
    five: &'a oxedi_core::spec::Spec,
    four: &'a oxedi_core::spec::Spec,
    bytes: &[u8],
    delims: oxedi_core::delimiters::Delimiters,
) -> &'a oxedi_core::spec::Spec {
    oxedi_core::spec::Spec::select(
        &[five, four],
        five,
        oxedi_core::tokenizer::Tokenizer::with_delimiters(bytes, delims),
    )
}

/// Pick the built-in spec the file declares, parse it with `delims` and project
/// it, masked when `mask` is given. Returns the chosen spec with the tables
/// and the diagnostics.
pub fn run_builtin<'a>(
    five: &'a oxedi_core::spec::Spec,
    four: &'a oxedi_core::spec::Spec,
    bytes: &[u8],
    delims: oxedi_core::delimiters::Delimiters,
    mask: Option<&oxedi_core::mask::Mask>,
) -> (
    &'a oxedi_core::spec::Spec,
    oxedi_core::column::Tables,
    Vec<oxedi_core::diagnostic::Diagnostic>,
) {
    let spec = select(five, four, bytes, delims);
    let (tables, diagnostics) = process(spec, bytes, delims, mask);
    (spec, tables, diagnostics)
}

/// Parse `bytes` with `delims` and project them with `spec`, masked when
/// `mask` is given.
pub fn process(
    spec: &oxedi_core::spec::Spec,
    bytes: &[u8],
    delims: oxedi_core::delimiters::Delimiters,
    mask: Option<&oxedi_core::mask::Mask>,
) -> (
    oxedi_core::column::Tables,
    Vec<oxedi_core::diagnostic::Diagnostic>,
) {
    let document = oxedi_core::document::Document::with_delimiters(bytes, delims).unwrap();
    oxedi_core::process::Processor::run(spec, &document, mask)
}

/// The diagnostics of `bytes` under `spec`, one rendered line each, ending in a newline.
pub fn diagnostics_text(
    spec: &oxedi_core::spec::Spec,
    bytes: &[u8],
    delims: oxedi_core::delimiters::Delimiters,
) -> String {
    let (_, diagnostics) = process(spec, bytes, delims, None);
    diagnostics.iter().map(|d| format!("{d}\n")).collect()
}

/// Feed every segment to a fresh engine, then `finish`, and return every event and the engine.
pub fn run_engine_keeping<'s, 'a>(
    spec: &'s oxedi_core::spec::Spec,
    segments: impl IntoIterator<Item = oxedi_core::segment::Segment<'a>>,
) -> (
    Vec<oxedi_core::engine::Event>,
    oxedi_core::engine::LoopEngine<'s>,
) {
    let mut engine = oxedi_core::engine::LoopEngine::new(spec);
    let mut events = Vec::new();
    for segment in segments {
        events.extend_from_slice(engine.feed(&segment));
    }
    events.extend_from_slice(engine.finish());
    (events, engine)
}

/// Feed every segment to a fresh engine, then `finish`, and return every event in order.
pub fn run_engine<'a>(
    spec: &oxedi_core::spec::Spec,
    segments: impl IntoIterator<Item = oxedi_core::segment::Segment<'a>>,
) -> Vec<oxedi_core::engine::Event> {
    run_engine_keeping(spec, segments).0
}

/// Tokenize `bytes` with `delims` and run the engine over the result.
pub fn events_of(
    spec: &oxedi_core::spec::Spec,
    bytes: &[u8],
    delims: oxedi_core::delimiters::Delimiters,
) -> Vec<oxedi_core::engine::Event> {
    run_engine(
        spec,
        oxedi_core::tokenizer::Tokenizer::with_delimiters(bytes, delims),
    )
}

/// Tokenize `bytes` with `delims`, run the engine and the structure checker
/// side by side, and return every diagnostic in order, `finish` included.
pub fn diagnostics_of(
    spec: &oxedi_core::spec::Spec,
    bytes: &[u8],
    delims: oxedi_core::delimiters::Delimiters,
) -> Vec<oxedi_core::diagnostic::Diagnostic> {
    let mut engine = oxedi_core::engine::LoopEngine::new(spec);
    let mut checker = oxedi_core::check::StructureChecker::new(spec, &delims);
    let mut diagnostics = Vec::new();
    for segment in oxedi_core::tokenizer::Tokenizer::with_delimiters(bytes, delims) {
        let events = engine.feed(&segment).to_vec();
        diagnostics.extend_from_slice(checker.on(&segment, &events, engine.path()));
    }
    diagnostics.extend_from_slice(checker.finish(engine.finish()));
    diagnostics
}

/// Human-readable location of the first difference between two line streams.
pub fn describe_diff(actual: &str, expected: &str) -> String {
    let Some(difference) = first_difference(expected, actual) else {
        return "no difference".to_string();
    };
    let line = difference.line;
    match (difference.expected, difference.actual) {
        (Line::Text(e), Line::Text(a)) => format!("line {line}: actual {a:?}, expected {e:?}"),
        (Line::End, Line::Text(a)) => format!(
            "expected ends at line {}; actual has {} extra line(s), first: {a:?}",
            line - 1,
            actual.lines().count() - (line - 1)
        ),
        (Line::Text(e), Line::End) => format!(
            "actual ends at line {}; expected has {} more line(s), first: {e:?}",
            line - 1,
            expected.lines().count() - (line - 1)
        ),
        (Line::End, Line::End) => "no difference".to_string(),
    }
}

/// Compares each `(path, actual)` pair with the committed file at `path`, or
/// writes `actual` there when `UPDATE_GOLDEN=1`, then reports every file
/// directly in `dir` that no pair names and every subdirectory of `dir` not
/// listed in `allowed_subdirs`. Returns one message per failure.
pub fn compare_goldens(
    dir: &Path,
    outputs: &[(PathBuf, String)],
    allowed_subdirs: &[&str],
) -> Vec<String> {
    let update = std::env::var("UPDATE_GOLDEN").as_deref() == Ok("1");
    let mut failures = Vec::new();
    for (path, actual) in outputs {
        if update {
            std::fs::create_dir_all(dir).unwrap();
            std::fs::write(path, actual).unwrap();
            continue;
        }
        let expected = std::fs::read_to_string(path).unwrap_or_else(|e| {
            panic!(
                "{}: {e}; run with UPDATE_GOLDEN=1 to create it",
                path.display()
            )
        });
        if *actual != expected {
            failures.push(format!(
                "{}: {}",
                path.display(),
                describe_diff(actual, &expected)
            ));
        }
    }
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() && !outputs.iter().any(|(named, _)| *named == path) {
                failures.push(format!(
                    "orphaned golden file with no test that compares it: {}",
                    path.display()
                ));
            } else if path.is_dir()
                && !allowed_subdirs
                    .iter()
                    .any(|name| entry.file_name() == *name)
            {
                failures.push(format!(
                    "unexpected golden subdirectory with no test that compares it: {}",
                    path.display()
                ));
            }
        }
    }
    failures
}

#[test]
fn compare_goldens_reports_orphan_files_and_unlisted_subdirectories() {
    let dir = std::env::temp_dir().join(format!("edi835_goldens_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("project")).unwrap();
    std::fs::create_dir_all(dir.join("stray")).unwrap();
    std::fs::write(dir.join("orphan.txt"), "x").unwrap();
    let failures = compare_goldens(&dir, &[], &["project"]);
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(failures.len(), 2, "{failures:#?}");
    assert!(failures.iter().any(|f| f.contains("orphan.txt")));
    assert!(failures.iter().any(|f| f.contains("stray")));
}

/// Every segment's `raw` bytes, back to back.
pub fn concat_raw(segments: &[oxedi_core::segment::Segment<'_>]) -> Vec<u8> {
    segments
        .iter()
        .flat_map(|s| s.raw.iter().copied())
        .collect()
}

/// The plain test dialect (`*`, `:`, `~`), with `?` as release when asked.
pub fn delimiters(use_release: bool) -> oxedi_core::delimiters::Delimiters {
    let delims = oxedi_core::delimiters::Delimiters::new(b'*', b':', b'~');
    if use_release {
        delims.with_release(b'?')
    } else {
        delims
    }
}

/// The names `names` holds more than once.
fn repeated<'a>(names: &[&'a str]) -> Vec<&'a str> {
    let mut twice = Vec::new();
    for (i, n) in names.iter().enumerate() {
        if names[..i].contains(n) && !twice.contains(n) {
            twice.push(*n);
        }
    }
    twice
}

/// Fails naming the files `named` lacks, the ones it names that `listed`
/// does not hold and the ones either list names twice, so a file added to one
/// list and not the other is found at a glance.
pub fn assert_same_names(what: &str, named: &[&str], listed: &[&str]) {
    let missing: Vec<&&str> = listed.iter().filter(|n| !named.contains(n)).collect();
    let unknown: Vec<&&str> = named.iter().filter(|n| !listed.contains(n)).collect();
    let (twice_named, twice_listed) = (repeated(named), repeated(listed));
    assert!(
        missing.is_empty()
            && unknown.is_empty()
            && twice_named.is_empty()
            && twice_listed.is_empty(),
        "{what}: missing {missing:?}, unknown {unknown:?}, named twice {twice_named:?}, \
         listed twice {twice_listed:?}"
    );
}

/// The built-in 835 at `version` with the merge patch `patch` over its model.
pub fn patched(
    version: oxedi_core::spec_load::Version,
    patch: &str,
) -> std::sync::Arc<oxedi_core::spec::Spec> {
    oxedi_core::spec_load::Builtin::find("835", version)
        .expect("the registry ships the 835 at every version")
        .loaded()
        .expect("a built-in's model reads")
        .merge_patch(patch)
        .expect("the patch merges into a valid spec")
        .spec
}

/// The compat patch package over the shipped stack, compiled.
pub fn compat() -> std::sync::Arc<oxedi_core::spec::Spec> {
    use oxedi_core::validate::{Validation, validate};
    let text = include_str!("../../../oxedi_py/python/oxedi/edi_835_parser/edi_835_parser.json");
    match validate(text, oxedi_core::spec_load::Builtin::packages()) {
        Validation::Yes(valid) => valid.loaded.spec,
        Validation::No(invalid) => panic!("{invalid}"),
    }
}

/// One row of the `edges` table: the child's loop and ordinal, the parent's
/// loop and ordinal, and the kind, in the table's column order.
pub type Edge = (String, i64, String, i64, String);

/// The rows of the `edges` table of `tables`, in order; fails when the table
/// is missing or a cell is not of its column's type.
pub fn edges(tables: &oxedi_core::column::Tables) -> Vec<Edge> {
    use oxedi_core::column::Cell;
    use oxedi_core::spec::{EDGES_TABLE, EdgeColumn};
    let table = tables
        .get(EDGES_TABLE)
        .expect("every spec lists an edges table");
    let cell = |column: EdgeColumn, row: usize| {
        table
            .column(column.name())
            .and_then(|data| data.get(row))
            .unwrap_or_else(|| panic!("edges row {row} has no {}", column.name()))
    };
    let text = |column: EdgeColumn, row: usize| match cell(column, row) {
        Cell::Binary(bytes) => String::from_utf8_lossy(bytes).into_owned(),
        other => panic!("edges row {row}: {} holds {other:?}", column.name()),
    };
    let number = |column: EdgeColumn, row: usize| match cell(column, row) {
        Cell::Int64(value) => value,
        other => panic!("edges row {row}: {} holds {other:?}", column.name()),
    };
    (0..table.len())
        .map(|row| {
            (
                text(EdgeColumn::ChildLoop, row),
                number(EdgeColumn::ChildOrdinal, row),
                text(EdgeColumn::ParentLoop, row),
                number(EdgeColumn::ParentOrdinal, row),
                text(EdgeColumn::Kind, row),
            )
        })
        .collect()
}

/// The tables with `table` rebuilt from `rows` (positions, repeats
/// allowed) and each cell passed through `edit(column, new row, cell)`.
pub fn rebuild<'a>(
    tables: &'a Tables,
    table: &str,
    rows: Option<&[usize]>,
    edit: impl Fn(&str, usize, Cell<'a>) -> Cell<'a>,
) -> Tables {
    let mut out = Vec::new();
    for original in tables {
        if original.name() != table {
            out.push(original.clone());
            continue;
        }
        let columns: Vec<(String, ColumnType)> = original
            .columns()
            .iter()
            .map(|(name, data)| (name.clone(), data.kind()))
            .collect();
        let mut rebuilt = Table::new(original.name(), columns);
        let all: Vec<usize> = (0..original.len()).collect();
        for (at, &row) in rows.unwrap_or(&all).iter().enumerate() {
            let cells: Vec<Cell<'a>> = original
                .columns()
                .iter()
                .map(|(name, data)| edit(name, at, data.get(row).unwrap()))
                .collect();
            rebuilt.push_row(&cells).unwrap();
        }
        out.push(rebuilt);
    }
    Tables::new(out)
}

/// One cell replaced.
pub fn set<'a>(
    tables: &'a Tables,
    table: &str,
    column: &str,
    row: usize,
    cell: Cell<'a>,
) -> Tables {
    rebuild(tables, table, None, |name, at, old| {
        if name == column && at == row {
            cell
        } else {
            old
        }
    })
}

/// Every table `bytes` reads into but the ones of a kind in `left_out`.
pub fn tables_but(spec: &Spec, bytes: &[u8], delims: Delimiters, left_out: &[TableKind]) -> Tables {
    let document = Document::with_delimiters(bytes, delims).expect("the file reads");
    let every = Processor::run_with(spec, &document, None, TableSet::All, derivation());
    let (tables, _) = every.expect("the built-ins derive their automatic tables");
    let defs = spec.tables_of(TableSet::All).expect("derived above");
    let kind = |table: &Table| {
        defs.iter()
            .find(|def| def.name == table.name())
            .unwrap()
            .kind
    };
    let kept = tables
        .iter()
        .filter(|table| !left_out.contains(&kind(table)));
    Tables::new(kept.cloned().collect())
}

/// The tables with every column of a loop table that refers to a table above
/// it empty.
pub fn without_references(spec: &Spec, tables: &Tables) -> Tables {
    let every = spec.tables_of(TableSet::All).unwrap();
    let loops = every
        .iter()
        .filter(|def| def.kind == TableKind::Automatic && def.segment.is_none());
    loops.fold(tables.clone(), |tables, def| {
        let refers = |name: &str| {
            def.ancestors
                .iter()
                .any(|&above| every[above].reference == name)
        };
        rebuild(&tables, &def.name, None, |column, _, cell| {
            if refers(column) { Cell::Null } else { cell }
        })
    })
}
