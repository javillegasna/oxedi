//! The full text of every finding, origin and write error.

use super::{at, bare};
use crate::delimiters::{DelimiterRole, IsaError};
use crate::diagnostic::{Diagnostic, Rule};
use crate::document::DocumentError;
use crate::spec::{EnvelopeField, Selector, SyntaxKind};
use crate::spec::{UnknownColumn, UnknownTable};
use crate::value::{ColumnType, ElementTextError};
use crate::write::*;

fn cell() -> ValueOrigin {
    ValueOrigin::Cell {
        table: "claims".into(),
        row: 3,
        column: "claim_id".into(),
    }
}

#[test]
fn origins_name_the_cell_the_row_or_the_envelope_field() {
    assert_eq!(
        cell().to_string(),
        "table \"claims\" row index 3 column \"claim_id\""
    );
    let row = ValueOrigin::Row {
        table: "claims".into(),
        row: 3,
    };
    assert_eq!(row.to_string(), "table \"claims\" row index 3");
    let field = ValueOrigin::Envelope {
        field: EnvelopeSource::Caller(EnvelopeField::SenderId),
    };
    assert_eq!(field.to_string(), "envelope field \"sender_id\"");
}

#[test]
fn findings_display_their_full_text() {
    let cases = [
        (
            Finding::DelimiterInValue {
                origin: cell(),
                place: at(b"CLP", 1),
                value: b"A:B".to_vec(),
                delimiter: b':',
                role: DelimiterRole::Component,
            },
            "table \"claims\" row index 3 column \"claim_id\" writes CLP01 with \"A:B\", which holds the component separator \":\"; a value cannot hold the interchange's delimiters",
        ),
        (
            Finding::NoEnvelopeRow {
                table: "group".into(),
            },
            "table \"group\" is not given or has no rows, so the file has no loop \"group\": give it a row per instance of the loop, as reading does",
        ),
        (
            Finding::MissingParent {
                table: "services".into(),
                row: 2,
                column: "claim".into(),
                value: Some(7),
                parent: "claims".into(),
            },
            "table \"services\" row index 2 column \"claim\" refers to \"row\" 7, which table \"claims\" lacks, so the row has no place in the file",
        ),
        (
            Finding::MissingParent {
                table: "services".into(),
                row: 2,
                column: "claim".into(),
                value: None,
                parent: "claims".into(),
            },
            "table \"services\" row index 2 column \"claim\" is null, so the row has no place in the file",
        ),
        (
            Finding::MismatchedReference {
                table: "services".into(),
                row: 4,
                column: "payment".into(),
                value: 1,
                through: "claim".into(),
                parent: "claims".into(),
                parent_row: 2,
                expected: 0,
            },
            "table \"services\" row index 4 column \"payment\" is 1, but the row it belongs to by column \"claim\", row index 2 of table \"claims\", has \"payment\" 0",
        ),
        (
            Finding::DuplicateRowNumber {
                table: "claims".into(),
                row: 4,
                value: 1,
                first: 1,
            },
            "table \"claims\" row index 4 carries \"row\" 1, which row index 1 already carries; references to it are ambiguous",
        ),
        (
            Finding::OutOfOrder {
                table: "services".into(),
                row: 0,
                column: "claim".into(),
                value: 2,
                previous: 6,
            },
            "table \"services\" row index 0 (column \"claim\" = 2) is written after row index 6; the rows of one parent must be together and in their parents' order",
        ),
        (
            Finding::NotWritable {
                origin: cell(),
                place: at(b"DTM", 2),
                value: "date32(2147483647)".into(),
                reason: ElementTextError::YearOutOfRange,
            },
            "table \"claims\" row index 3 column \"claim_id\" holds date32(2147483647), which DTM02 cannot hold: a date needs a year from 1 to 9999",
        ),
        (
            Finding::ReadBack {
                origin: Some(cell()),
                diagnostic: Box::new(Diagnostic::new(
                    Rule::UnknownSegment {
                        segment_id: b"ZZ".to_vec(),
                    },
                    Some(4),
                    None,
                    None,
                    Vec::new(),
                    b"ZZ".to_vec(),
                )),
            },
            "table \"claims\" row index 3 column \"claim_id\": SNIP 1 · segment \"ZZ\" is not part of the structure: no open loop holds it and it opens no loop · segment #4 · at the root · datum \"ZZ\"",
        ),
        (
            Finding::ReadBack {
                origin: None,
                diagnostic: Box::new(Diagnostic::new(
                    Rule::UnknownSegment {
                        segment_id: b"ZZ".to_vec(),
                    },
                    None,
                    None,
                    None,
                    Vec::new(),
                    Vec::new(),
                )),
            },
            "the written file: SNIP 1 · segment \"ZZ\" is not part of the structure: no open loop holds it and it opens no loop · end of stream · at the root · datum \"\"",
        ),
    ];
    for (finding, text) in cases {
        assert_eq!(finding.to_string(), text);
    }
}

#[test]
fn an_envelope_loop_without_an_occurrence_displays_its_full_text() {
    let refusal = Refusal::EnvelopeWithoutOccurrence {
        loop_name: "interchange".into(),
        trigger: bare(b"ISA"),
    };
    assert_eq!(
        refusal.to_string(),
        "the envelope loop \"interchange\" declares no occurrence for its trigger \"ISA\" with no conditions, so its header cannot be placed"
    );
}

#[test]
fn a_loop_under_several_parents_displays_its_full_text() {
    let refusal = Refusal::LoopUnderSeveralParents {
        table: "lines".into(),
        column: Some("claim_id".into()),
        loop_name: "line".into(),
        inside: Some("claim".into()),
        parents: vec!["b".into(), "c".into()],
    };
    assert_eq!(
        refusal.to_string(),
        "table \"lines\" column \"claim_id\" reads loop \"line\" inside loop \"claim\", which sits under several parents (\"b\", \"c\"); a declared table does not write a loop under several parents yet, the automatic tables of the spec do"
    );
}

#[test]
fn write_errors_display_their_full_text() {
    let plan = PlanError {
        spec: "s".into(),
        refusals: vec![Refusal::SeveralAnchorLoops {
            table: "names".into(),
            loops: vec!["1000A".into(), "1000B".into()],
        }],
    };
    let cases = [
        (
            WriteError::Plan(plan),
            "spec \"s\" cannot be written (1 reason)\n1. table \"names\" is anchored on 2 loops (\"1000A\", \"1000B\"); a written row opens one loop instance and nothing in the row says which",
        ),
        (
            WriteError::UnknownTable(UnknownTable {
                name: "notes".into(),
                tables: vec!["claims".into(), "payments".into()],
            }),
            "table \"notes\" is not a table of the spec; its tables are \"claims\", \"payments\"",
        ),
        (
            WriteError::UnknownColumn(UnknownColumn {
                table: "claims".into(),
                column: "color".into(),
                columns: vec!["row".into(), "segment".into()],
            }),
            "table \"claims\" has no column \"color\" in the spec; its columns are \"row\", \"segment\"",
        ),
        (
            WriteError::ColumnType {
                table: "claims".into(),
                column: "charge_amount".into(),
                expected: ColumnType::Decimal128 {
                    precision: 38,
                    scale: 2,
                }
                .into(),
                found: ColumnType::Int64 { scale: 0 }.into(),
            },
            "table \"claims\" column \"charge_amount\" is int64; the spec makes it decimal128(38, 2)",
        ),
        (
            WriteError::SameDelimiter {
                first: DelimiterRole::Element,
                second: DelimiterRole::Repetition,
                byte: b'^',
            },
            "the element separator and the repetition separator are both \"^\"; each delimiter needs its own byte",
        ),
        (
            WriteError::DelimiterNotAllowed {
                role: DelimiterRole::Component,
                byte: b' ',
            },
            "the component separator \" \" is a letter, a digit or white space, which values hold",
        ),
        (
            WriteError::NoRepetition {
                version: b"00501".to_vec(),
            },
            "the interchange version \"00501\" (ISA12) carries a repetition separator in ISA11, but the envelope field \"delimiters.repetition\" is not set; set it to the separator to write",
        ),
        (
            WriteError::Unreadable(DocumentError::Isa(IsaError::NotIsa {
                found: b"GS".to_vec(),
                byte_order_mark: false,
                whitespace: 0,
            })),
            "the written file could not be read back: input does not start with an ISA segment (found bytes [47 53])",
        ),
        (
            WriteError::Findings(vec![
                Finding::DuplicateRowNumber {
                    table: "claims".into(),
                    row: 4,
                    value: 1,
                    first: 1,
                },
                Finding::OutOfOrder {
                    table: "services".into(),
                    row: 0,
                    column: "claim".into(),
                    value: 2,
                    previous: 6,
                },
            ]),
            "the tables do not make a valid file (2 findings); nothing was written\n1. table \"claims\" row index 4 carries \"row\" 1, which row index 1 already carries; references to it are ambiguous\n2. table \"services\" row index 0 (column \"claim\" = 2) is written after row index 6; the rows of one parent must be together and in their parents' order",
        ),
    ];
    for (error, text) in cases {
        assert_eq!(error.to_string(), text);
    }
    let one = WriteError::Findings(vec![Finding::DuplicateRowNumber {
        table: "claims".into(),
        row: 4,
        value: 1,
        first: 1,
    }]);
    assert!(
        one.to_string().starts_with(
            "the tables do not make a valid file (1 finding); nothing was written\n1. "
        )
    );
    assert!(std::error::Error::source(&one).is_none());
}

#[test]
fn errors_that_print_their_inner_error_do_not_chain_to_it() {
    use std::error::Error;
    let plan = WriteError::Plan(PlanError {
        spec: "s".into(),
        refusals: Vec::new(),
    });
    assert!(plan.source().is_none());
    let unreadable = WriteError::Unreadable(DocumentError::Isa(IsaError::NotIsa {
        found: b"GS".to_vec(),
        byte_order_mark: false,
        whitespace: 0,
    }));
    assert!(unreadable.to_string().contains("found bytes [47 53]"));
    assert!(unreadable.source().is_none());
}

#[test]
fn a_repeat_names_its_anchor_segment() {
    let refusal = Refusal::RepeatWithoutInstances {
        table: "t".into(),
        loop_name: "2100".into(),
        segment: b"CAS".to_vec(),
    };
    assert!(refusal.to_string().contains("writes one \"CAS\" per row"));
}

#[test]
fn a_where_source_reads_its_conditions() {
    let conditioned = Selector::conditioned(b"DTM", &[(1, b"232".to_vec())]);
    assert_eq!(conditioned.to_string(), "\"DTM\" where {1: \"232\"}");
    assert_eq!(Selector::conditioned(b"DTM", &[]).to_string(), "\"DTM\"");
}

#[test]
fn a_syntax_rule_without_source_names_what_to_add_and_what_to_remove() {
    let cases = [
        (
            SyntaxKind::Conditional,
            &[4, 5][..],
            &[5][..],
            "C0405",
            "AA05 has no column and no code to write",
            "add a column for AA05, or remove the column or code that writes AA04",
        ),
        (
            SyntaxKind::Paired,
            &[3, 4, 5],
            &[4, 5],
            "P030405",
            "AA04 and AA05 have no column and no code to write",
            "add columns for AA04 and AA05, or remove the column or code that writes AA03",
        ),
        (
            SyntaxKind::Paired,
            &[3, 4, 5],
            &[5],
            "P030405",
            "AA05 has no column and no code to write",
            "add a column for AA05, or remove the columns or codes that write AA03 and AA04",
        ),
    ];
    for (kind, positions, without_source, rule, unkept, remedy) in cases {
        let refusal = Refusal::SyntaxRuleWithoutSource {
            table: Some("t".into()),
            loop_name: "L".into(),
            occurrence: "x".into(),
            segment: b"AA".to_vec(),
            kind,
            positions: positions.to_vec(),
            without_source: without_source.to_vec(),
        };
        assert_eq!(
            refusal.to_string(),
            format!(
                "syntax rule {rule} of AA cannot hold in occurrence \"x\" of loop \"L\", which \
                 table \"t\" writes: {unkept}"
            )
        );
        assert_eq!(refusal.remedy(), remedy);
    }
}
