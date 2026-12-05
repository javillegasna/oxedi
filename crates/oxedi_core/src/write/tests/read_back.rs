//! A row that breaks a syntax rule: reading the written file back names the
//! cell of the element at fault, also when that cell is null.

use crate::column::Cell;
use crate::delimiters::Delimiters;
use crate::diagnostic::Rule;
use crate::document::Document;
use crate::process::Processor;
use crate::spec::test_support::{builtin, patched};
use crate::spec_load::Version;
use crate::write::{Envelope, Finding, ValueOrigin, write_with_findings};

/// A balanced 5010 file whose payer technical contact (`PER*BL`) has a
/// number in `PER04`.
const BALANCED_5010: &[u8] = include_bytes!("../../../tests/fixtures/balanced_5010_sample.txt");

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
    let document = Document::parse(broken.as_bytes()).unwrap();
    let (tables, _) = Processor::run(&spec, &document, None);
    let number = tables
        .get("payments")
        .and_then(|table| table.column("payer_technical_contact_number"))
        .and_then(|column| column.get(0));
    assert_eq!(number, Some(Cell::Null));
    let mut envelope = Envelope::with_ids("SENDER", "RECEIVER", 19_723, 45_000);
    envelope.delimiters = Delimiters::new(b'*', b':', b'~').with_repetition(b'^');
    let (_, findings) = write_with_findings(&spec, &tables, &envelope).unwrap();
    let broken_rules: Vec<&Finding> = findings
        .iter()
        .filter(|finding| {
            matches!(finding, Finding::ReadBack { diagnostic, .. }
                if matches!(diagnostic.rule, Rule::SyntaxRuleBroken { .. }))
        })
        .collect();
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
        "table \"payments\" row 0 column \"payer_technical_contact_number\": SNIP 2 · syntax \
         rule P0304 of PER is broken: PER03 and PER04 go together, and PER04 is missing or \
         empty · segment #10, element 4 · at interchange#1/group#1/transaction#1/1000A#1 · \
         datum \"\""
    );
}
