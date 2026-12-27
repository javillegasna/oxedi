//! What each refusal says to do.

use std::borrow::Cow;
use std::collections::HashSet;

use super::{at, bare};
use crate::spec::{Selector, SyntaxKind};
use crate::write::{LoopWriter, Refusal};

fn s(text: &str) -> String {
    text.to_string()
}

/// The refusal of a table anchored on, or a column reading, a loop under two parents.
fn several_parents(column: Option<&str>) -> Refusal {
    Refusal::LoopUnderSeveralParents {
        table: s("claims"),
        column: column.map(s),
        loop_name: s("claim"),
        inside: None,
        parents: vec![s("b"), s("c")],
    }
}

#[test]
fn every_refusal_says_what_to_do() {
    let cases = vec![
        (
            Refusal::RequiredLoopWithoutSource {
                loop_name: s("2100"),
                parent: s("2000"),
                trigger: bare(b"NM1"),
            },
            "anchor a table on the loop or add a column that reads it, or make the loop \
             situational in the guide",
        ),
        (
            Refusal::RequiredOccurrenceWithoutSource {
                loop_name: s("2100"),
                occurrence: s("PER"),
                selector: Selector::Occurrence {
                    segment: b"PER".to_vec(),
                    qualifier: None,
                },
            },
            "add a column that writes the occurrence, or make it situational in the guide",
        ),
        (
            Refusal::RequiredElementWithoutSource {
                table: None,
                loop_name: s("2100"),
                occurrence: s("NM1"),
                place: at(b"NM1", 2),
                name: s("Entity Type"),
            },
            "add a column that writes the element, give it a single code, or make it \
             situational in the guide",
        ),
        (
            Refusal::AmbiguousSource {
                table: s("t"),
                column: None,
                loop_name: s("2100"),
                source: Selector::conditioned(b"DTM", &[]),
                candidates: vec![],
            },
            "anchor the table on a segment that occurs once in the loop",
        ),
        (
            Refusal::AmbiguousSource {
                table: s("t"),
                column: Some(s("c")),
                loop_name: s("2100"),
                source: Selector::conditioned(b"DTM", &[]),
                candidates: vec![],
            },
            "name an occurrence the loop has with \"occurrence\", or give the column a \
             \"where\" that matches exactly one",
        ),
        (
            Refusal::PickNotContiguous {
                table: s("t"),
                column: s("c"),
                loop_name: s("2100"),
                occurrence: s("DTM"),
                picks: vec![s("2")],
            },
            "renumber the picks of the occurrence's columns from 1 with none missing, or keep \
             a lone \"last\"",
        ),
        (
            Refusal::WrittenByAnotherTable {
                table: s("t"),
                column: s("c"),
                loop_name: s("2100"),
                writer: LoopWriter::Table(s("u")),
            },
            "remove the column, or move it to the table that writes the loop, when a table does",
        ),
        (
            Refusal::DuplicateSource {
                table: s("t"),
                column: s("c"),
                other: s("d"),
                loop_name: s("2100"),
                occurrence: s("CLP"),
                place: at(b"CLP", 1),
            },
            "remove one of the two columns",
        ),
        (
            Refusal::EnvelopeColumn {
                table: s("t"),
                column: s("c"),
                loop_name: s("ISA"),
                occurrence: s("ISA"),
            },
            "remove the column; the writer takes the envelope's values from the caller's \
             envelope",
        ),
        (
            Refusal::EnvelopeWithoutOccurrence {
                loop_name: s("interchange"),
                trigger: bare(b"ISA"),
            },
            "declare the occurrence the loop's trigger opens on",
        ),
        (
            Refusal::AnchoredByAnotherTable {
                table: s("t"),
                loop_name: s("2100"),
                other: s("u"),
            },
            "anchor one of the two tables on a segment of the loop, or remove one of them",
        ),
        (
            Refusal::SeveralAnchorLoops {
                table: s("t"),
                loops: vec![s("1000A"), s("1000B")],
            },
            "anchor the table on one loop",
        ),
        (
            several_parents(None),
            "anchor the table on a loop that neither sits under several parents nor inside one \
             that does, or write the automatic tables of the spec",
        ),
        (
            several_parents(Some("id")),
            "anchor the table on a loop under which the column reads one copy, such as a parent \
             in the loop's list that no other parent in it sits under; or remove the column; or \
             write the automatic tables of the spec",
        ),
        (
            Refusal::RepeatWithoutInstances {
                table: s("t"),
                loop_name: s("2100"),
                segment: b"CAS".to_vec(),
            },
            "anchor a table on the loop or add a column that reads it",
        ),
        (
            Refusal::CodeOutsideList {
                table: s("t"),
                column: None,
                loop_name: s("2100"),
                occurrence: s("PER"),
                place: at(b"PER", 1),
                value: s("ZZ"),
                codes: vec![s("BL")],
            },
            "change the fixed code to one the list allows, or add it to the code list in the \
             guide",
        ),
        (
            Refusal::SyntaxRuleWithoutSource {
                table: Some(s("t")),
                loop_name: s("L"),
                occurrence: s("x"),
                segment: b"AA".to_vec(),
                kind: SyntaxKind::Paired,
                positions: vec![3, 4],
                without_source: vec![4],
            },
            "add a column for AA04, or remove the column or code that writes its partner",
        ),
    ];
    assert_eq!(cases.len(), 17);
    for (refusal, expected) in &cases {
        assert_eq!(refusal.remedy(), *expected, "{refusal}");
    }
    let distinct: HashSet<Cow<str>> = cases.iter().map(|(refusal, _)| refusal.remedy()).collect();
    assert_eq!(distinct.len(), 17);
}
