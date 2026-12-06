//! A row that breaks a syntax rule, or a hierarchical level written out of
//! sequence or with a parent pointer that disagrees with its nesting: reading
//! the written file back names the cell of the element at fault, also when
//! that cell is null.

use crate::column::{Cell, Tables};
use crate::delimiters::Delimiters;
use crate::diagnostic::{ParentFault, Rule};
use crate::document::Document;
use crate::process::Processor;
use crate::spec::Spec;
use crate::spec::test_support::{builtin, patched};
use crate::spec_load::Version;
use crate::write::{Envelope, Finding, ValueOrigin, write_with_findings};

/// A balanced 5010 file whose payer technical contact (`PER*BL`) has a
/// number in `PER04`.
const BALANCED_5010: &[u8] = include_bytes!("../../../tests/fixtures/balanced_5010_sample.txt");

/// Reads `text` with `spec` and writes its tables back: the tables, the
/// written bytes and the findings.
fn read_and_write(spec: &Spec, text: &str) -> (Tables, Vec<u8>, Vec<Finding>) {
    let document = Document::parse(text.as_bytes()).unwrap();
    let (tables, _) = Processor::run(spec, &document, None);
    let mut envelope = Envelope::with_ids("SENDER", "RECEIVER", 19_723, 45_000);
    envelope.delimiters = Delimiters::new(b'*', b':', b'~').with_repetition(b'^');
    let (written, findings) = write_with_findings(spec, &tables, &envelope).unwrap();
    (tables, written, findings)
}

/// The findings of reading the written file back whose rule is `kind`.
fn read_back<'f>(findings: &'f [Finding], kind: &str) -> Vec<&'f Finding> {
    let of_kind = |finding: &&Finding| matches!(finding, Finding::ReadBack { diagnostic, .. } if diagnostic.rule.kind() == kind);
    findings.iter().filter(of_kind).collect()
}

/// The built-in 5010 with `LX` as a hierarchical level, `LX01` its id and
/// `LX02` its parent pointer, which the `claims` column `header_parent` reads.
fn levels_spec() -> Spec {
    patched(
        &builtin(Version::V5010),
        r#"{"segments":{"LX":{"elements":{"2":{"name":"parent_number","type":"AN"}},"hierarchy":{"id":1,"parent":2}}},
            "tables":{"claims":{"columns":{"header_parent":{"loop":"2000","occurrence":"header_number","element":2}}}}}"#,
    )
    .unwrap()
}

/// The 0-based index of the first segment of `written` with this id whose
/// first element is `first`.
fn index_of(written: &[u8], id: &[u8], first: &[u8]) -> usize {
    let document = Document::parse(written).unwrap();
    let mut joined = Vec::new();
    document
        .segments()
        .position(|segment| segment.id == id && segment.text(1, b':', &mut joined) == Some(first))
        .unwrap()
}

#[test]
fn a_row_that_breaks_a_pair_is_a_finding_on_its_column() {
    let spec = patched(
        &builtin(Version::V5010),
        r#"{"segments":{"PER":{"syntax":["P0304"]}}}"#,
    )
    .unwrap();
    let text = String::from_utf8(BALANCED_5010.to_vec()).unwrap();
    let broken = text.replace(
        "PER*BL*EDI SUPPORT*TE*8005559876*EM*edi@example.com~",
        "PER*BL*EDI SUPPORT*TE~",
    );
    assert_ne!(broken, text);
    let (tables, _, findings) = read_and_write(&spec, &broken);
    let number = tables
        .get("payments")
        .and_then(|table| table.column("payer_technical_contact_number"))
        .and_then(|column| column.get(0));
    assert_eq!(number, Some(Cell::Null));
    let broken_rules = read_back(&findings, "SyntaxRuleBroken");
    let [finding @ Finding::ReadBack { origin, .. }] = broken_rules.as_slice() else {
        panic!("{findings:?}");
    };
    assert_eq!(
        *origin,
        Some(ValueOrigin::Cell {
            table: "payments".to_string(),
            row: 0,
            column: "payer_technical_contact_number".to_string(),
        })
    );
    assert_eq!(
        finding.to_string(),
        "table \"payments\" row index 0 column \"payer_technical_contact_number\": SNIP 2 · syntax \
         rule P0304 of PER is broken: PER03 and PER04 go together, and PER04 is missing or \
         empty · segment #10, element 4 · at interchange#1/group#1/transaction#1/1000A#1 · \
         datum \"\""
    );
}

#[test]
fn a_level_written_out_of_sequence_is_a_finding_on_its_column() {
    let spec = levels_spec();
    let text = String::from_utf8(BALANCED_5010.to_vec()).unwrap();
    let shifted = text.replace("LX*2~", "LX*3~");
    assert_ne!(shifted, text);
    let (_, written, findings) = read_and_write(&spec, &shifted);
    let out_of_sequence = read_back(&findings, "HierarchyIdOutOfSequence");
    let [finding @ Finding::ReadBack { origin, diagnostic }] = out_of_sequence.as_slice() else {
        panic!("{findings:?}");
    };
    assert!(matches!(
        &diagnostic.rule,
        Rule::HierarchyIdOutOfSequence { expected: 2, element: 1, scope, .. }
            if scope == "transaction"
    ));
    assert_eq!(diagnostic.datum, b"3");
    assert_eq!(
        *origin,
        Some(ValueOrigin::Cell {
            table: "claims".to_string(),
            row: 2,
            column: "header_number".to_string(),
        })
    );
    let transaction = index_of(&written, b"ST", b"835");
    let level = index_of(&written, b"LX", b"3");
    assert_eq!(
        finding.to_string(),
        format!(
            "table \"claims\" row index 2 column \"header_number\": SNIP 2 · LX01 is out of \
             sequence: hierarchical levels count up from 1 within loop \"transaction\" opened at \
             segment #{transaction}, and this is level 2: write 2 · segment #{level}, element 1 · \
             at interchange#1/group#1/transaction#1/2000#2 · datum \"3\""
        )
    );
    assert_eq!(
        read_back(&findings, "HierarchyParentMismatch"),
        Vec::<&Finding>::new()
    );
}

#[test]
fn a_parent_pointer_on_a_top_level_is_a_finding_on_its_column() {
    let spec = levels_spec();
    let text = String::from_utf8(BALANCED_5010.to_vec()).unwrap();
    let pointed = text.replace("LX*2~", "LX*2*1~");
    assert_ne!(pointed, text);
    let (_, written, findings) = read_and_write(&spec, &pointed);
    assert_eq!(
        read_back(&findings, "HierarchyIdOutOfSequence"),
        Vec::<&Finding>::new()
    );
    let mismatches = read_back(&findings, "HierarchyParentMismatch");
    let [finding @ Finding::ReadBack { origin, diagnostic }] = mismatches.as_slice() else {
        panic!("{findings:?}");
    };
    assert!(matches!(
        &diagnostic.rule,
        Rule::HierarchyParentMismatch {
            element: 2,
            fault: ParentFault::OnTopLevel,
            ..
        }
    ));
    assert_eq!(diagnostic.datum, b"1");
    assert_eq!(
        *origin,
        Some(ValueOrigin::Cell {
            table: "claims".to_string(),
            row: 2,
            column: "header_parent".to_string(),
        })
    );
    let level = index_of(&written, b"LX", b"2");
    assert_eq!(
        finding.to_string(),
        format!(
            "table \"claims\" row index 2 column \"header_parent\": SNIP 2 · LX02 points to a parent, \
             but this hierarchical level is a top level: no level encloses it; leave LX02 empty \
             · segment #{level}, element 2 · at \
             interchange#1/group#1/transaction#1/2000#2 · datum \"1\""
        )
    );
}
