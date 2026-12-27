//! The text of the writer's message pieces.

use super::wording::{
    Matches, Numbered, ReadBackOrigin, Reference, Source, WrittenBy, WrittenLoop,
};
use crate::problem::text::Counted;
use crate::write::ValueOrigin;

#[test]
fn every_piece_says_its_branches_in_full() {
    let source = |column| Source("claims", column).to_string();
    let reference = |value| Reference(value, "claims").to_string();
    let count = |count| Counted(count, "finding", "findings").to_string();
    let written = |column, inside| {
        let loop_name = "line";
        WrittenLoop {
            table: "claims",
            column,
            loop_name,
            inside,
        }
        .to_string()
    };
    let row = ValueOrigin::Row {
        table: "claims".into(),
        row: 3,
    };
    let two = ["a".to_string(), "b".to_string()];
    let cases = [
        (source(Some("status")), "table \"claims\" column \"status\""),
        (source(None), "table \"claims\" anchor segment"),
        (
            written(Some("id"), Some("claim")),
            "table \"claims\" column \"id\" reads loop \"line\" inside loop \"claim\"",
        ),
        (
            written(None, None),
            "table \"claims\" is anchored on loop \"line\"",
        ),
        (
            WrittenBy(Some("claims")).to_string(),
            ", written by table \"claims\",",
        ),
        (WrittenBy(None).to_string(), ", which no table writes,"),
        (Matches(&[]).to_string(), "matches none of its occurrences"),
        (
            Matches(&two).to_string(),
            "matches 2 of its occurrences (\"a\", \"b\")",
        ),
        (
            reference(Some(7)),
            "refers to \"row\" 7, which table \"claims\" lacks",
        ),
        (reference(None), "is null"),
        (
            ReadBackOrigin(Some(&row)).to_string(),
            "table \"claims\" row index 3",
        ),
        (ReadBackOrigin(None).to_string(), "the written file"),
        (count(1), "1 finding"),
        (count(0), "0 findings"),
        (count(2), "2 findings"),
        (Numbered(&["a", "b"]).to_string(), "\n1. a\n2. b"),
        (Numbered::<&str>(&[]).to_string(), ""),
    ];
    for (text, expected) in cases {
        assert_eq!(text, expected);
    }
}

#[test]
fn edge_errors_display_their_full_text() {
    use crate::spec::EdgeColumn;
    use crate::write::{EdgeFault, WriteError};
    let edge = |row, fault| WriteError::Edge { row, fault }.to_string();
    let first = "the edges table is refused at the first fault, in row order, of the first check that fails (its cells, the rows it names, the reference columns):";
    let cases = [
        (
            edge(
                5,
                EdgeFault::Null {
                    column: EdgeColumn::ParentOrdinal,
                },
            ),
            "table \"edges\" row index 5: column \"parent_ordinal\" is null; an edge names its child and its parent: fill it, or drop the row",
        ),
        (
            edge(
                6,
                EdgeFault::NotAnOrdinal {
                    column: EdgeColumn::ChildOrdinal,
                    value: 0,
                },
            ),
            "table \"edges\" row index 6: column \"child_ordinal\" is 0; ordinals count from 1: write the instance's ordinal",
        ),
        (
            edge(
                6,
                EdgeFault::UnknownLoop {
                    column: EdgeColumn::ChildLoop,
                    name: b"2999".to_vec(),
                },
            ),
            "table \"edges\" row index 6: column \"child_loop\" names loop \"2999\", which the spec does not define: name one of its loops",
        ),
        (
            edge(
                0,
                EdgeFault::UnknownKind {
                    value: b"sibling".to_vec(),
                },
            ),
            "table \"edges\" row index 0: column \"kind\" is \"sibling\"; the only kind is \"nesting\": write \"nesting\"",
        ),
        (
            edge(
                6,
                EdgeFault::NotAParent {
                    child: "2110".into(),
                    parent: "transaction".into(),
                    parents: vec!["2100".into()],
                },
            ),
            "table \"edges\" row index 6: loop \"2110\" does not sit in loop \"transaction\" in the spec, only in \"2100\": name the instance it sits in",
        ),
        (
            edge(
                0,
                EdgeFault::NotAParent {
                    child: "interchange".into(),
                    parent: "group".into(),
                    parents: Vec::new(),
                },
            ),
            "table \"edges\" row index 0: loop \"interchange\" does not sit in loop \"group\" in the spec, which puts it in no loop: drop the row",
        ),
        (
            edge(
                14,
                EdgeFault::DuplicateChild {
                    loop_name: "2110".into(),
                    ordinal: 1,
                    first: 6,
                },
            ),
            "table \"edges\" row index 14: instance \"2110\"#1 already has its parent in row index 6; an instance has one parent: drop one of the rows",
        ),
        (
            edge(
                9,
                EdgeFault::NoSuchRow {
                    loop_name: "2100".into(),
                    ordinal: 7,
                    table: "claims".into(),
                },
            ),
            "table \"edges\" row index 9: column \"parent_ordinal\" names \"2100\"#7, but table \"claims\" has no row whose \"row\" is 7: give that row, drop the edge, or leave the edges table out",
        ),
        (
            edge(
                9,
                EdgeFault::Contradicts {
                    table: "services".into(),
                    table_row: 2,
                    column: "claim".into(),
                    value: 2,
                    edges: 1,
                },
            ),
            "the edges from table \"edges\" row index 9 lead table \"services\" row index 2 to \"claim\" 1, but its column \"claim\" is 2: make them agree, or leave the column empty to take the edges' value",
        ),
        (
            edge(
                9,
                EdgeFault::PassedBy {
                    table: "2300".into(),
                    table_row: 0,
                    column: "2000C".into(),
                    value: 1,
                },
            ),
            "the edges from table \"edges\" row index 9 lead table \"2300\" row index 0 through no \"2000C\", but its column \"2000C\" is 1: make them agree, or leave the column empty",
        ),
    ];
    for (text, expected) in cases {
        assert_eq!(text, format!("{first} {expected}"));
    }
    let long = edge(
        3,
        EdgeFault::UnknownLoop {
            column: EdgeColumn::ParentLoop,
            name: [b'x'; 40].to_vec(),
        },
    );
    assert_eq!(
        long,
        format!(
            "{first} table \"edges\" row index 3: column \"parent_loop\" names loop \"{}\"..., which the spec does not define: name one of its loops",
            "x".repeat(32)
        )
    );
    let missing = WriteError::EdgesColumnMissing {
        column: EdgeColumn::Kind,
    };
    assert_eq!(
        missing.to_string(),
        "table \"edges\" has no column \"kind\"; its columns are \"child_loop\", \"child_ordinal\", \"parent_loop\", \"parent_ordinal\", \"kind\": add the column, or leave the edges table out"
    );
    assert!(std::error::Error::source(&missing).is_none());
    let error = WriteError::Edge {
        row: 0,
        fault: EdgeFault::UnknownKind { value: Vec::new() },
    };
    assert!(std::error::Error::source(&error).is_none());
}

#[test]
fn the_errors_about_the_tables_given_say_which_to_leave_out() {
    let mixed = crate::write::WriteError::MixedTables {
        declared: "claims".into(),
        automatic: "2000".into(),
    };
    assert_eq!(
        mixed.to_string(),
        "table \"claims\" is declared by the spec and table \"2000\" is an automatic table, and a write reads one set or the other: leave out the automatic tables, or the declared ones"
    );
    let several = crate::write::WriteError::SeveralInterchanges {
        table: "interchange".into(),
        rows: 2,
    };
    assert_eq!(
        several.to_string(),
        "table \"interchange\" has 2 rows, and a write makes one interchange: write the rows of each interchange on their own"
    );
    for error in [mixed, several] {
        assert!(std::error::Error::source(&error).is_none());
    }
}
