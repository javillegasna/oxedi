//! The 837P written from its automatic tables: a claim, its loops and its
//! segments sit under a subscriber or under a patient, and each row goes
//! under the nearest one it refers to.

mod common;

use common::{builtin_837p, rebuild, set, tables_but, without_references};
use oxedi_core::column::{Cell, Tables};
use oxedi_core::delimiters::Delimiters;
use oxedi_core::diagnostic::Diagnostic;
use oxedi_core::document::Document;
use oxedi_core::process::Processor;
use oxedi_core::spec::{EDGES_TABLE, Spec};
use oxedi_core::write::{EdgeFault, Envelope, Finding, WriteError, write, write_with_findings};

/// One subscriber with two patients, each with a claim.
const PATIENTS: &str = "patient_claims.837";

/// The fixtures the writer reorders: it writes the occurrences that share a
/// `pos` in name order, not in the guide's.
const REORDERED: &[&str] = &[
    "claim_repeats.837",
    "other_payers.837",
    "line_repeats.837",
    "line_adjudication.837",
];

fn envelope() -> Envelope {
    Envelope::new("ZZ", "SENDER", "ZZ", "RECEIVER", 19_723, 45_000)
}

/// The spec of a fixture and the tables it reads into.
fn read(name: &str) -> (&'static Spec, Tables) {
    read_bytes(name, &common::load_fixture_837p(name))
}

/// The spec of fixture `name` and the tables `bytes`, that file edited, read
/// into.
fn read_bytes(name: &str, bytes: &[u8]) -> (&'static Spec, Tables) {
    let delims = Delimiters::from_isa(bytes).expect("the fixture has an ISA");
    let spec = builtin_837p(name, bytes, delims);
    (spec, tables_but(spec, bytes, delims, &[]))
}

/// The segments of a file, one of the interchange or of a group as its id
/// alone: the `Envelope` gives its values.
fn segments(bytes: &[u8]) -> Vec<String> {
    let text = String::from_utf8_lossy(bytes);
    let shown = |segment: &str| {
        let id = segment.split('*').next().unwrap_or_default();
        let is_envelope = ["ISA", "GS", "GE", "IEA"].contains(&id);
        if is_envelope { id } else { segment }.to_string()
    };
    (text
        .split('~')
        .map(str::trim)
        .filter(|segment| !segment.is_empty()))
    .map(shown)
    .collect()
}

/// Orders each run of segments with one id by their first element, two alike
/// as they stand.
fn by_qualifier(segments: &mut [String]) {
    fn parts(segment: &str) -> (&str, &str) {
        let mut parts = segment.split(['*', ':']);
        let id = parts.next().unwrap_or_default();
        (id, parts.next().unwrap_or_default())
    }
    for run in segments.chunk_by_mut(|a, b| parts(a).0 == parts(b).0) {
        run.sort_by(|a, b| parts(a).cmp(&parts(b)));
    }
}

fn diagnostics(spec: &Spec, bytes: &[u8]) -> Vec<Diagnostic> {
    let document = Document::parse(bytes).expect("the file has an ISA");
    Processor::run(spec, &document, None).1
}

fn without_edges(tables: &Tables) -> Tables {
    let kept = tables.iter().filter(|table| table.name() != EDGES_TABLE);
    Tables::new(kept.cloned().collect())
}

/// The findings of writing `tables`.
fn findings(spec: &Spec, tables: &Tables) -> Vec<Finding> {
    write_with_findings(spec, tables, &envelope())
        .expect("the tables fit the spec")
        .1
}

#[test]
fn every_837p_writes_back_segment_for_segment() {
    for (name, bytes, _) in common::fixtures_837p_all() {
        let (spec, tables) = read(name);
        let (written, _) = write_with_findings(spec, &tables, &envelope())
            .unwrap_or_else(|error| panic!("{name}: {error}"));
        let (mut written, mut file) = (segments(&written), segments(&bytes));
        if REORDERED.contains(&name) {
            assert_ne!(written, file, "{name}: no longer reordered");
            by_qualifier(&mut written);
            by_qualifier(&mut file);
        }
        assert_eq!(written, file, "{name}");
    }
}

#[test]
fn a_clean_837p_writes_without_a_finding() {
    for (name, ..) in common::fixtures_837p() {
        let (spec, tables) = read(name);
        assert_eq!(findings(spec, &tables), [], "{name}");
    }
}

#[test]
fn a_file_with_level_faults_writes_back_with_the_same_ones() {
    let name = "hierarchy_faults.837";
    let (spec, tables) = read(name);
    let read_back = |finding: Finding| match finding {
        Finding::ReadBack { diagnostic, .. } => diagnostic.rule,
        other => panic!("{other}"),
    };
    let written: Vec<_> = findings(spec, &tables).into_iter().map(read_back).collect();
    let bytes = common::load_fixture_837p(name);
    let faults: Vec<_> = diagnostics(spec, &bytes)
        .into_iter()
        .map(|found| found.rule)
        .collect();
    assert_eq!(written, faults);
}

#[test]
fn the_reference_columns_alone_and_the_edges_alone_place_the_rows() {
    for (name, ..) in common::fixtures_837p() {
        let (spec, tables) = read(name);
        let written = write(spec, &tables, &envelope());
        assert!(written.is_ok(), "{name}");
        assert_eq!(
            write(spec, &without_edges(&tables), &envelope()),
            written,
            "{name}"
        );
        let bare = without_references(spec, &tables);
        assert_eq!(write(spec, &bare, &envelope()), written, "{name}");
    }
}

#[test]
fn a_stale_level_number_is_refused_with_the_number_to_write() {
    let (spec, tables) = read(PATIENTS);
    let column = "patient_hierarchical_level_hl01";
    let stale = set(&tables, "2000C", column, 1, Cell::Binary(b"7"));
    let Err(error) = write(spec, &stale, &envelope()) else {
        panic!("a level number that skips is refused");
    };
    let text = error.to_string();
    let level = "table \"2000C\" row index 1 column \"patient_hierarchical_level_hl01\"";
    assert!(text.contains(level), "{text}");
    assert!(text.contains("this is level 4: write 4 "), "{text}");
}

#[test]
fn a_claim_that_names_another_subscriber_than_its_patient_is_a_finding() {
    let (spec, tables) = read("hierarchy_faults.837");
    let given = set(&without_edges(&tables), "2300", "2000B", 1, Cell::Int64(3));
    assert_eq!(
        findings(spec, &given).first(),
        Some(&Finding::MismatchedReference {
            table: "2300".into(),
            row: 1,
            column: "2000B".into(),
            value: 3,
            through: "2000C".into(),
            parent: "2000C".into(),
            parent_row: 0,
            expected: 1,
        })
    );
}

#[test]
fn a_claim_with_no_reference_misses_its_subscriber() {
    let (spec, tables) = read(PATIENTS);
    let lost = rebuild(
        &without_edges(&tables),
        "2300",
        None,
        |column, row, cell| {
            if row == 0 && ["2000B", "2000C"].contains(&column) {
                Cell::Null
            } else {
                cell
            }
        },
    );
    assert_eq!(
        findings(spec, &lost).first(),
        Some(&Finding::MissingParent {
            table: "2300".into(),
            row: 0,
            column: "2000B".into(),
            value: None,
            parent: "2000B".into(),
        })
    );
}

#[test]
fn claims_out_of_their_patients_order_are_a_finding_on_the_patient() {
    let (spec, tables) = read(PATIENTS);
    let swapped = rebuild(
        &without_edges(&tables),
        "2300",
        Some(&[1, 0]),
        |_, _, cell| cell,
    );
    assert!(findings(spec, &swapped).contains(&Finding::OutOfOrder {
        table: "2300".into(),
        row: 0,
        column: "2000C".into(),
        value: 2,
        previous: 1,
    }));
}

#[test]
fn edges_that_pass_by_the_patient_a_claim_names_are_refused() {
    let (spec, tables) = read(PATIENTS);
    let edges = tables.get(EDGES_TABLE).unwrap();
    let is = |row: usize, column: &str, name: &[u8]| {
        edges.column(column).unwrap().get(row) == Some(Cell::Binary(name))
    };
    let at = (0..edges.len())
        .find(|&row| is(row, "child_loop", b"2300"))
        .unwrap();
    let moved = set(
        &tables,
        EDGES_TABLE,
        "parent_loop",
        at,
        Cell::Binary(b"2000B"),
    );
    let error = write(spec, &moved, &envelope()).unwrap_err();
    let fault = EdgeFault::PassedBy {
        table: "2300".into(),
        table_row: 0,
        column: "2000C".into(),
        value: 1,
    };
    assert_eq!(error, WriteError::Edge { row: at, fault });
}

#[test]
fn segment_rows_open_the_optional_loop_they_sit_in() {
    let provider = b"NM1*82*1*TESTPERSON*THETA****XX*1999000999~REF*G2*ID01~REF*LU*ID02~";
    let bytes = common::inserted(common::load_fixture_837p(PATIENTS), b"LX*1~", provider);
    let (spec, tables) = read_bytes(PATIENTS, &bytes);
    let unnamed = rebuild(&tables, "2300", None, |column, _, cell| {
        let of_the_loop = column.starts_with("rendering_provider");
        if of_the_loop { Cell::Null } else { cell }
    });
    let (written, _) = write_with_findings(spec, &unnamed, &envelope()).unwrap();
    let written = segments(&written);
    for id in ["REF*G2*ID01", "REF*LU*ID02"] {
        assert!(written.iter().any(|segment| segment == id), "{written:?}");
    }
    assert!(!written.iter().any(|segment| segment.contains("THETA")));
}
