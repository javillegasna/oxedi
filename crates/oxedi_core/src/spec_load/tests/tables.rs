//! Table definitions and their errors.

use super::{TABLED, assert_model_faults, compat, table_error, with_tables};
use crate::spec::*;
use crate::spec_load::*;
use crate::vocabulary::Pick;

#[test]
fn tables_are_read_in_name_order_with_their_sources() {
    let spec = Spec::from_json(TABLED).unwrap();
    let names: Vec<&str> = spec.tables().iter().map(|t| t.name.as_str()).collect();
    assert_eq!(
        names,
        vec!["adjustments", "bodies", "heads", "lines", "edges"]
    );
    let id = |name: &str| spec.loop_id(name).unwrap();
    let heads = spec.table("heads").unwrap();
    assert_eq!(heads.reference, "head");
    assert_eq!(heads.loops, vec![id("A")]);
    assert_eq!((heads.segment.as_ref(), heads.repeat), (None, None));
    assert_eq!(
        heads.columns,
        vec![
            (
                "code".to_string(),
                ColumnSource::Element {
                    loop_id: None,
                    segment: b"AA".to_vec(),
                    conditions: Vec::new(),
                    occurrence: None,
                    pick: Pick::First,
                    element: 1,
                    component: None,
                }
            ),
            (
                "note".to_string(),
                ColumnSource::Element {
                    loop_id: Some(id("D")),
                    segment: b"DD".to_vec(),
                    conditions: vec![(1, b"N".to_vec())],
                    occurrence: None,
                    pick: Pick::First,
                    element: 2,
                    component: None,
                }
            ),
        ]
    );
    assert_eq!(
        spec.table("bodies").unwrap().columns[1].1,
        ColumnSource::SegmentIndex {
            loop_id: Some(id("C")),
            segment: b"C1".to_vec(),
            conditions: Vec::new(),
            occurrence: None,
            pick: Pick::First,
        }
    );
    let adjustments = spec.table("adjustments").unwrap();
    assert_eq!(
        adjustments.reference, "adjustments",
        "ref defaults to the name"
    );
    assert_eq!(adjustments.loops, vec![id("B"), id("C")]);
    assert_eq!(adjustments.segment.as_deref(), Some(&b"AJ"[..]));
    assert_eq!(adjustments.repeat, Some(Repeat { from: 2, step: 2 }));
    assert_eq!(
        adjustments.columns,
        vec![
            (
                "amount".to_string(),
                ColumnSource::GroupElement {
                    offset: 1,
                    component: None
                }
            ),
            (
                "kind".to_string(),
                ColumnSource::Element {
                    loop_id: None,
                    segment: b"AJ".to_vec(),
                    conditions: Vec::new(),
                    occurrence: None,
                    pick: Pick::First,
                    element: 1,
                    component: None,
                }
            ),
            (
                "reason".to_string(),
                ColumnSource::GroupElement {
                    offset: 0,
                    component: None
                }
            ),
        ]
    );
    assert_eq!(spec.table("missing"), None);
}

#[test]
fn a_table_hangs_from_the_tables_anchored_above_it() {
    let spec = Spec::from_json(TABLED).unwrap();
    let index = |name: &str| spec.tables().iter().position(|t| t.name == name).unwrap();
    let (adjustments, bodies, heads, lines) = (
        index("adjustments"),
        index("bodies"),
        index("heads"),
        index("lines"),
    );
    let table = |i: usize| &spec.tables()[i];
    assert_eq!(
        (table(heads).parent, table(heads).ancestors.clone()),
        (None, vec![])
    );
    assert_eq!(table(bodies).parent, Some(heads));
    assert_eq!(table(lines).ancestors, vec![heads, bodies]);
    assert_eq!(
        table(adjustments).ancestors,
        vec![heads, bodies, lines],
        "a segment table anchored in B and C hangs from the deepest chain"
    );
    assert_eq!(table(adjustments).parent, Some(lines));
}

#[test]
fn a_table_whose_anchors_sit_under_different_tables_refers_to_each() {
    let json = with_tables(
        r#"{"b":{"loops":["B"]},"d":{"loops":["D"]},"x":{"loops":["C","D"],"segment":"XX"}}"#,
    );
    let spec = Spec::from_json(&json).unwrap();
    let name = |index: usize| spec.tables()[index].name.as_str();
    let x = spec.table("x").unwrap();
    let ancestors: Vec<&str> = x.ancestors.iter().map(|&index| name(index)).collect();
    assert_eq!(ancestors, ["b", "d"]);
    assert_eq!(x.parent.map(name), Some("d"));
}

#[test]
fn a_table_above_of_several_names_is_refused_when_it_is_not_the_parent() {
    // `x` sits under `b` through `C` and under `d` through `D`: `d` is its
    // parent, and `b`, anchored on `B` and `E`, is above it on one chain only.
    let json = with_tables(
        r#"{"b":{"loops":["B","E"]},"d":{"loops":["D"]},"x":{"loops":["C","D"],"segment":"XX"}}"#,
    )
    .replace(
        r#""D":"#,
        r#""E":{"parent":"A","trigger":{"segment":"EE"}},"D":"#,
    );
    let err = Spec::from_json(&json).unwrap_err();
    assert!(
        matches!(&err, SpecError::BadTable { table, column: None, reason: TableDefError::ParentOfSeveralNames { parent, loops } }
            if table == "x" && parent == "b" && *loops == ["B", "E"]),
        "{err:?}"
    );
}

#[test]
fn element_definitions_are_found_by_segment_position_and_component() {
    let spec = Spec::from_json(TABLED).unwrap();
    assert_eq!(spec.element_def(b"BB", 2, None).unwrap().name, "amount");
    assert_eq!(spec.element_def(b"CC", 1, Some(2)).unwrap().name, "value");
    assert_eq!(spec.element_def(b"CC", 1, Some(3)), None);
    assert_eq!(spec.element_def(b"BB", 9, None), None);
    assert_eq!(spec.element_def(b"ZZ", 1, None), None);
}

#[test]
fn bad_tables_are_rejected_with_the_table_the_column_and_the_reason() {
    let cases: Vec<(&str, &str, Option<&str>, TableDefError)> = vec![
        (
            r#"{"":{"loops":["A"]}}"#,
            "",
            None,
            TableDefError::EmptyName { what: "table name" },
        ),
        (r#"{"t":{"loops":[]}}"#, "t", None, TableDefError::NoLoops),
        (
            r#"{"t":{"loops":["A","B","A"]}}"#,
            "t",
            None,
            TableDefError::DuplicateLoop {
                loop_name: "A".into(),
            },
        ),
        (
            r#"{"t":{"loops":["A"],"segment":"AA","repeat":{"from":2,"step":2},"columns":{"c":{"group_element":0,"where":{"1":"X"}}}}}"#,
            "t",
            Some("c"),
            TableDefError::AnchorSegmentOnly {
                key: "where",
                anchor_segment: "AA".into(),
                written: r#"{"1":"X"}"#.into(),
            },
        ),
        (
            r#"{"t":{"loops":["Z"]}}"#,
            "t",
            None,
            TableDefError::UnknownLoop { name: "Z".into() },
        ),
        (
            r#"{"t":{"loops":["A"],"ref":""}}"#,
            "t",
            None,
            TableDefError::EmptyName { what: "ref" },
        ),
        (
            r#"{"t":{"loops":["A"],"ref":"segment"}}"#,
            "t",
            None,
            TableDefError::ReservedName {
                name: "segment".into(),
            },
        ),
        (
            r#"{"t":{"loops":["A"],"ref":"loop"}}"#,
            "t",
            None,
            TableDefError::ReservedName {
                name: "loop".into(),
            },
        ),
        (
            r#"{"edges":{"loops":["A"]}}"#,
            "edges",
            None,
            TableDefError::EdgesName {
                name: "edges".into(),
            },
        ),
        (
            r#"{"file":{"loops":["A"]}}"#,
            "file",
            None,
            TableDefError::ReservedTableName {
                table: ReservedTable::File,
            },
        ),
        (
            r#"{"*":{"loops":["A"]}}"#,
            "*",
            None,
            TableDefError::ReservedTableName {
                table: ReservedTable::Every,
            },
        ),
        (
            r#"{"t":{"loops":["A"],"ref":"edges"}}"#,
            "t",
            None,
            TableDefError::EdgesName {
                name: "edges".into(),
            },
        ),
        (
            r#"{"a":{"loops":["A"],"ref":"x"},"b":{"loops":["B"],"ref":"x"}}"#,
            "b",
            None,
            TableDefError::RefTaken {
                name: "x".into(),
                table: "a".into(),
            },
        ),
        (
            r#"{"t":{"loops":["A"],"repeat":{"from":1,"step":2}}}"#,
            "t",
            None,
            TableDefError::RepeatWithoutSegment,
        ),
        (
            r#"{"t":{"loops":["A"],"segment":"AA","repeat":{"from":0,"step":2}}}"#,
            "t",
            None,
            TableDefError::ZeroPosition { key: "repeat.from" },
        ),
        (
            r#"{"t":{"loops":["A"],"segment":"AA","repeat":{"from":1,"step":0}}}"#,
            "t",
            None,
            TableDefError::ZeroStep,
        ),
        (
            r#"{"t":{"loops":["C","A"]}}"#,
            "t",
            None,
            TableDefError::NestedAnchors {
                outer: "A".into(),
                inner: "C".into(),
            },
        ),
        (
            r#"{"a":{"loops":["B"]},"b":{"loops":["D","B"]}}"#,
            "b",
            None,
            TableDefError::SharedAnchor {
                loop_name: "B".into(),
                other: "a".into(),
            },
        ),
        (
            r#"{"t":{"loops":["A"],"columns":{"":{"segment":"AA","element":1}}}}"#,
            "t",
            Some(""),
            TableDefError::EmptyName {
                what: "column name",
            },
        ),
        (
            r#"{"t":{"loops":["A"],"columns":{"row":{"segment":"AA","element":1}}}}"#,
            "t",
            Some("row"),
            TableDefError::ReservedName { name: "row".into() },
        ),
        (
            r#"{"t":{"loops":["A"],"columns":{"loop":{"segment":"AA","element":1}}}}"#,
            "t",
            Some("loop"),
            TableDefError::ReservedName {
                name: "loop".into(),
            },
        ),
        (
            r#"{"a":{"loops":["A"],"ref":"head"},"b":{"loops":["B"],"columns":{"head":{"segment":"BB","element":1}}}}"#,
            "b",
            Some("head"),
            TableDefError::ReservedName {
                name: "head".into(),
            },
        ),
        (
            r#"{"t":{"loops":["A"],"columns":{"c":{"segment":"AA"}}}}"#,
            "t",
            Some("c"),
            TableDefError::SourceCount { found: 0 },
        ),
        (
            r#"{"t":{"loops":["A"],"columns":{"c":{"segment":"AA","element":1,"segment_index":true}}}}"#,
            "t",
            Some("c"),
            TableDefError::SourceCount { found: 2 },
        ),
        (
            r#"{"t":{"loops":["A"],"columns":{"c":{"segment":"AA","segment_index":true,"component":1}}}}"#,
            "t",
            Some("c"),
            TableDefError::ComponentOnIndex,
        ),
        (
            r#"{"t":{"loops":["A"],"columns":{"c":{"segment":"AA","element":0}}}}"#,
            "t",
            Some("c"),
            TableDefError::ZeroPosition { key: "element" },
        ),
        (
            r#"{"t":{"loops":["A"],"columns":{"c":{"segment":"AA","element":1,"component":0}}}}"#,
            "t",
            Some("c"),
            TableDefError::ZeroPosition { key: "component" },
        ),
        (
            r#"{"t":{"loops":["A"],"columns":{"":{"segment":"AA"}}}}"#,
            "t",
            Some(""),
            TableDefError::EmptyName {
                what: "column name",
            },
        ),
        (
            r#"{"t":{"loops":["A"],"columns":{"c":{"segment":"AA","component":0}}}}"#,
            "t",
            Some("c"),
            TableDefError::SourceCount { found: 0 },
        ),
        (
            r#"{"t":{"loops":["A"],"columns":{"c":{"segment":"AA","segment_index":true,"component":0}}}}"#,
            "t",
            Some("c"),
            TableDefError::ComponentOnIndex,
        ),
        (
            r#"{"t":{"loops":["A"],"columns":{"c":{"segment":"AA","element":0,"component":0}}}}"#,
            "t",
            Some("c"),
            TableDefError::ZeroPosition { key: "element" },
        ),
        (
            r#"{"t":{"loops":["A"],"segment":"AA","columns":{"c":{"loop":"B","element":0}}}}"#,
            "t",
            Some("c"),
            TableDefError::ZeroPosition { key: "element" },
        ),
        (
            r#"{"t":{"loops":["A"],"columns":{"c":{"group_element":0}}}}"#,
            "t",
            Some("c"),
            TableDefError::GroupWithoutRepeat,
        ),
        (
            r#"{"t":{"loops":["A"],"segment":"AA","repeat":{"from":2,"step":3},"columns":{"c":{"group_element":3}}}}"#,
            "t",
            Some("c"),
            TableDefError::OffsetBeyondStep { offset: 3, step: 3 },
        ),
        (
            r#"{"t":{"loops":["A"],"segment":"AA","columns":{"c":{"loop":"B","element":1}}}}"#,
            "t",
            Some("c"),
            TableDefError::AnchorSegmentOnly {
                key: "loop",
                anchor_segment: "AA".into(),
                written: r#""B""#.into(),
            },
        ),
        (
            r#"{"t":{"loops":["A"],"columns":{"c":{"element":1}}}}"#,
            "t",
            Some("c"),
            TableDefError::NeedsSegment,
        ),
        (
            r#"{"t":{"loops":["A"],"columns":{"c":{"loop":"Z","segment":"ZZ","element":1}}}}"#,
            "t",
            Some("c"),
            TableDefError::UnknownLoop { name: "Z".into() },
        ),
        (
            r#"{"t":{"loops":["B","D"],"columns":{"c":{"loop":"C","segment":"CC","element":1}}}}"#,
            "t",
            Some("c"),
            TableDefError::UnrelatedLoop {
                loop_name: "C".into(),
                anchor: "D".into(),
            },
        ),
        (
            r#"{"t":{"loops":["C"],"columns":{"c":{"loop":"D","segment":"DD","element":1}}}}"#,
            "t",
            Some("c"),
            TableDefError::UnrelatedLoop {
                loop_name: "D".into(),
                anchor: "C".into(),
            },
        ),
        (
            r#"{"parties":{"loops":["B","D"],"ref":"party"},"notes":{"loops":["C"]}}"#,
            "notes",
            None,
            TableDefError::ParentOfSeveralNames {
                parent: "parties".into(),
                loops: vec!["B".into(), "D".into()],
            },
        ),
    ];
    for (tables, expected_table, expected_column, expected_reason) in cases {
        let err = table_error(tables);
        assert!(
            matches!(&err, SpecError::BadTable { table, column, reason } if table == expected_table && column.as_deref() == expected_column && *reason == expected_reason),
            "{tables}: {err:?}"
        );
    }
    assert_eq!(
        table_error(
            r#"{"t":{"loops":["A"],"columns":{"c":{"segment":"AA","where":{"01":"X"},"element":1}}}}"#
        )
        .to_string(),
        "spec: at tables.t.columns.c.where: column \"where\" key \"01\" is not a position: positions are 1-based integers written in canonical form"
    );
}

#[test]
fn a_column_or_table_reading_a_segment_its_loop_never_holds_is_rejected() {
    let json = |tables: &str| {
        format!(
            r#"{{"name":"t","loops":{{
                    "A":{{"trigger":{{"segment":"AA"}},"occurrences":{{"aa":{{"segment":"AA","pos":0}},"a1":{{"segment":"A1","pos":1}}}},"end":"AE"}},
                    "B":{{"parent":"A","trigger":{{"segment":"BB"}}}}
                }},"tables":{tables}}}"#
        )
    };
    let held = json(
        r#"{"t":{"loops":["A"],"columns":{
                "a":{"segment":"AA","element":1},
                "b":{"segment":"A1","element":1},
                "c":{"segment":"AE","element":1}}},
               "u":{"loops":["A"],"segment":"A1","columns":{"x":{"element":1}}}}"#,
    );
    assert!(Spec::from_json(&held).is_ok());
    let bad_column =
        json(r#"{"t":{"loops":["A"],"columns":{"c":{"segment":"REFF","element":1}}}}"#);
    assert_eq!(
        Spec::from_json(&bad_column).unwrap_err().to_string(),
        "table \"t\" column \"c\": segment \"REFF\" is neither the trigger nor a segment of loop \"A\", so it is never read there"
    );
    let bad_loop =
        json(r#"{"t":{"loops":["A"],"columns":{"c":{"loop":"B","segment":"A1","element":1}}}}"#);
    assert!(matches!(
        Spec::from_json(&bad_loop).unwrap_err(),
        SpecError::BadTable {
            reason: TableDefError::SegmentNotHeld { ref loop_name, .. },
            ..
        } if loop_name == "B"
    ));
    let bad_table = json(r#"{"t":{"loops":["A"],"segment":"REFF","columns":{"c":{"element":1}}}}"#);
    assert!(matches!(
        Spec::from_json(&bad_table).unwrap_err(),
        SpecError::BadTable {
            column: None,
            reason: TableDefError::SegmentNotHeld { ref segment, ref loop_name },
            ..
        } if segment == "REFF" && loop_name == "A"
    ));
}

#[test]
fn a_segment_index_column_must_name_a_segment_its_loop_holds() {
    let json = |tables: &str| {
        format!(
            r#"{{"name":"t","loops":{{
                    "A":{{"trigger":{{"segment":"AA"}},"occurrences":{{"aa":{{"segment":"AA","pos":0}},"a1":{{"segment":"A1","pos":1}}}}}},
                    "B":{{"parent":"A","trigger":{{"segment":"BB"}}}}
                }},"tables":{tables}}}"#
        )
    };
    let held = json(
        r#"{"t":{"loops":["A"],"columns":{
                "a":{"segment":"AA","segment_index":true},
                "b":{"segment":"A1","segment_index":true}}}}"#,
    );
    assert!(Spec::from_json(&held).is_ok());
    let bad_anchor =
        json(r#"{"t":{"loops":["A"],"columns":{"c":{"segment":"REFF","segment_index":true}}}}"#);
    assert_eq!(
        Spec::from_json(&bad_anchor).unwrap_err().to_string(),
        "table \"t\" column \"c\": segment \"REFF\" is neither the trigger nor a segment of loop \"A\", so it is never read there"
    );
    let bad_loop = json(
        r#"{"t":{"loops":["A"],"columns":{"c":{"loop":"B","segment":"A1","segment_index":true}}}}"#,
    );
    assert_eq!(
        Spec::from_json(&bad_loop).unwrap_err().to_string(),
        "table \"t\" column \"c\": segment \"A1\" is neither the trigger nor a segment of loop \"B\", so it is never read there"
    );
}

#[test]
fn anchor_conflicts_show_the_datum_as_the_spec_writes_it() {
    let err = table_error(
        r#"{"t":{"loops":["A"],"segment":"AA","columns":{"c":{"element":1,"where":{"2":"X"}}}}}"#,
    );
    assert_eq!(
        err.to_string(),
        "table \"t\" column \"c\": \"where\" ({\"2\":\"X\"}) does not apply in a table anchored on segment \"AA\": its columns read that segment"
    );
}

#[test]
fn empty_segment_ids_in_tables_name_their_key() {
    let cases = [
        (r#"{"t":{"loops":["A"],"segment":""}}"#, "tables.t.segment"),
        (
            r#"{"t":{"loops":["A"],"columns":{"c":{"segment":"","element":1}}}}"#,
            "tables.t.columns.c.segment",
        ),
    ];
    for (tables, expected_key) in cases {
        let err = table_error(tables);
        assert!(
            matches!(&err, SpecError::EmptySegmentId { loop_name: None, key } if key == expected_key),
            "{tables}: {err:?}"
        );
    }
}

#[test]
fn a_table_the_model_refuses_fails_at_its_path() {
    let cases = [
        (
            r#"{"t":{"loops":["A"],"anchor":"x"}}"#,
            "spec: at tables.t.anchor: unknown field `anchor`, expected one of `loops`, `ref`, `segment`, `phi_seed`, `repeat`, `columns`",
        ),
        (
            r#"{"t":{"loops":["A"],"columns":{"c":{"elemnt":1}}}}"#,
            "spec: at tables.t.columns.c.elemnt: unknown field `elemnt`, expected one of `loop`, `segment`, `where`, `occurrence`, `pick`, `element`, `component`, `group_element`, `segment_index`, `phi`",
        ),
        (
            r#"{"t":{"loops":["A"],"repeat":{"from":1,"step":2,"to":3}}}"#,
            "spec: at tables.t.repeat.to: unknown field `to`, expected `from` or `step`",
        ),
        (
            r#"{"t":{"segment":"AA"}}"#,
            "spec: at tables.t: missing field `loops`",
        ),
        (
            r#"{"t":{"loops":["A"],"repeat":{"from":1}}}"#,
            "spec: at tables.t.repeat: missing field `step`",
        ),
        (
            r#"{"t":[]}"#,
            "spec: at tables.t: invalid type: sequence, expected a table object",
        ),
        (
            r#"{"t":{"loops":["A"],"repeat":[2,3]}}"#,
            "spec: at tables.t.repeat: invalid type: sequence, expected a repeat object",
        ),
        (
            r#"{"t":{"loops":["A"],"columns":[]}}"#,
            "spec: at tables.t.columns: invalid type: sequence, expected a map",
        ),
        (
            r#"{"t":{"loops":["A"],"columns":{"c":"CLP01"}}}"#,
            "spec: at tables.t.columns.c: invalid type: string \"CLP01\", expected a column object",
        ),
        (
            r#"{"t":{"loops":["A"],"columns":{"c":{"segment":"AA","element":1,"where":["X"]}}}}"#,
            "spec: at tables.t.columns.c.where: invalid type: sequence, expected a map",
        ),
        (
            r#"{"t":{"loops":["A"],"repeat":null}}"#,
            "spec: at tables.t.repeat: invalid type: null, expected a repeat object",
        ),
        (
            r#"{"t":{"loops":["A"],"columns":null}}"#,
            "spec: at tables.t.columns: invalid type: null, expected a map",
        ),
        (
            r#"{"t":{"loops":["A"],"columns":{"c":{"segment_index":null}}}}"#,
            "spec: at tables.t.columns.c.segment_index: invalid type: null, expected a boolean",
        ),
        (
            r#"{"t":{"loops":["A"],"columns":{"c":{"segment":"AA","element":1,"where":null}}}}"#,
            "spec: at tables.t.columns.c.where: invalid type: null, expected a map",
        ),
    ];
    assert_model_faults(&cases, table_error);
}

#[test]
fn table_errors_display_the_table_the_column_and_every_reason() {
    let cases = [
        (TableDefError::EmptyName { what: "ref" }, "the ref is empty"),
        (
            TableDefError::NoLoops,
            "\"loops\" is empty; a table anchors in at least one loop",
        ),
        (
            TableDefError::DuplicateLoop {
                loop_name: "2100".into(),
            },
            "loop \"2100\" is listed more than once in \"loops\"",
        ),
        (
            TableDefError::UnknownLoop {
                name: "2101".into(),
            },
            "loop \"2101\" does not exist",
        ),
        (
            TableDefError::ReservedName { name: "row".into() },
            "the name \"row\" is taken by an automatic column",
        ),
        (
            TableDefError::EdgesName {
                name: "edges".into(),
            },
            "the name \"edges\" is taken by the automatic table that links each loop instance to its parent; choose another name",
        ),
        (
            TableDefError::ReservedTableName {
                table: ReservedTable::File,
            },
            "the name \"file\" is one a binding gives a meaning of its own (one of \"diagnostics\", \"file\", \"segments\", \"elements\", \"*\"); rename the table",
        ),
        (
            TableDefError::ReservedLoopName {
                loop_name: "row".into(),
                clash: LoopNameClash::AutomaticColumn,
            },
            "loop \"row\" would name an automatic table and its reference column, and that name is taken by the automatic columns row, loop and segment; rename the loop",
        ),
        (
            TableDefError::ReservedLoopName {
                loop_name: "edges".into(),
                clash: LoopNameClash::EdgesTable,
            },
            "loop \"edges\" would name an automatic table and its reference column, and that name is taken by the automatic table that links each loop instance to its parent; rename the loop",
        ),
        (
            TableDefError::ReservedLoopName {
                loop_name: "segments".into(),
                clash: LoopNameClash::ReservedTable(ReservedTable::Segments),
            },
            "loop \"segments\" would name an automatic table and its reference column, and that name is one a binding gives a meaning of its own (one of \"diagnostics\", \"file\", \"segments\", \"elements\", \"*\"); rename the loop",
        ),
        (
            TableDefError::RefTaken {
                name: "claim".into(),
                table: "claims".into(),
            },
            "\"ref\" \"claim\" is already used by table \"claims\"",
        ),
        (
            TableDefError::RepeatWithoutSegment,
            "\"repeat\" requires \"segment\": only a segment's elements repeat",
        ),
        (TableDefError::ZeroStep, "\"repeat.step\" is 0"),
        (
            TableDefError::ZeroPosition { key: "element" },
            "\"element\" must be a 1-based position; found 0",
        ),
        (
            TableDefError::OffsetBeyondStep { offset: 3, step: 3 },
            "\"group_element\" 3 is outside a group of 3 elements (offsets start at 0)",
        ),
        (
            TableDefError::NestedAnchors {
                outer: "2100".into(),
                inner: "2110".into(),
            },
            "anchor loops \"2100\" and \"2110\" nest; a table without \"segment\" anchors in loops that do not",
        ),
        (
            TableDefError::SharedAnchor {
                loop_name: "2100".into(),
                other: "claims".into(),
            },
            "loop \"2100\" already anchors table \"claims\"; a loop anchors at most one table without \"segment\"",
        ),
        (
            TableDefError::UnrelatedLoop {
                loop_name: "1000A".into(),
                anchor: "2100".into(),
            },
            "loop \"1000A\" is neither anchor loop \"2100\", a loop inside it nor a loop above it",
        ),
        (
            TableDefError::UnknownOccurrence {
                loop_name: "2100".into(),
                occurrence: "patient".into(),
                known: Box::new(["claim".into(), "patient_name".into()]),
            },
            "loop \"2100\" has no occurrence \"patient\"; it declares \"claim\", \"patient_name\"",
        ),
        (
            TableDefError::UnknownOccurrence {
                loop_name: "2100".into(),
                occurrence: "patient".into(),
                known: Box::new([]),
            },
            "loop \"2100\" has no occurrence \"patient\"; it declares none",
        ),
        (
            TableDefError::OccurrenceAndSegment {
                key: "where",
                written: r#"{"1":"QC"}"#.into(),
            },
            "\"occurrence\" already names the segment and its qualifier; \"where\" ({\"1\":\"QC\"}) does not go with it",
        ),
        (
            TableDefError::OccurrenceSegments {
                occurrence: "amount".into(),
                segments: Box::new(LoopSegments {
                    first_loop: "2100".into(),
                    first_segment: "AMT".into(),
                    loop_name: "2110".into(),
                    segment: "QTY".into(),
                }),
            },
            "occurrence \"amount\" is segment \"AMT\" in anchor loop \"2100\" but segment \"QTY\" in anchor loop \"2110\"; name the loop to read with \"loop\"",
        ),
        (
            TableDefError::AfterAnchor {
                occurrence: "provider_adjustment".into(),
                positions: Box::new(AnchorPositions {
                    loop_name: "transaction".into(),
                    pos: 30100,
                    anchor: "2100".into(),
                    anchor_pos: 20100,
                }),
            },
            "occurrence \"provider_adjustment\" (position 30100) of loop \"transaction\" comes after anchor loop \"2100\" opens (position 20100): its segments arrive after the rows are appended, so the column never fills",
        ),
        (
            TableDefError::PickNeedsOccurrence {
                written: r#""last""#.into(),
            },
            "\"pick\" (\"last\") requires \"occurrence\": only a named occurrence has a known repeat",
        ),
        (
            TableDefError::PickOnSingle {
                loop_name: "2100".into(),
                occurrence: "patient_name".into(),
                pick: Pick::Nth(2),
            },
            "occurrence \"patient_name\" of loop \"2100\" appears at most once, so \"pick\" (2) has nothing to choose from",
        ),
        (
            TableDefError::PickBeyondMax {
                nth: 3,
                loop_name: "2110".into(),
                occurrence: "service_date".into(),
                max: 2,
            },
            "\"pick\" 3 is past occurrence \"service_date\" of loop \"2110\", which repeats at most 2 times",
        ),
        (
            TableDefError::SegmentNotHeld {
                segment: "REFF".into(),
                loop_name: "2100".into(),
            },
            "segment \"REFF\" is neither the trigger nor a segment of loop \"2100\", so it is never read there",
        ),
        (
            TableDefError::AnchorSegmentOnly {
                key: "where",
                anchor_segment: "CLP".into(),
                written: r#"{"1":"X"}"#.into(),
            },
            "\"where\" ({\"1\":\"X\"}) does not apply in a table anchored on segment \"CLP\": its columns read that segment",
        ),
        (
            TableDefError::AnchorSegmentOnly {
                key: "segment",
                anchor_segment: "CLP".into(),
                written: r#""SVC""#.into(),
            },
            "\"segment\" (\"SVC\") does not apply in a table anchored on segment \"CLP\": its columns read that segment",
        ),
        (
            TableDefError::NeedsSegment,
            "the column names no \"segment\" or \"occurrence\" to read",
        ),
        (
            TableDefError::GroupWithoutRepeat,
            "\"group_element\" requires the table's \"repeat\"",
        ),
        (
            TableDefError::SourceCount { found: 2 },
            "a column takes exactly one of \"element\", \"group_element\" or \"segment_index\"; found 2",
        ),
        (
            TableDefError::ComponentOnIndex,
            "\"component\" does not apply to \"segment_index\"",
        ),
        (
            TableDefError::PartOfRepeating {
                segment: "CTX".into(),
                element: 1,
                max: 10,
            },
            "element 1 of segment \"CTX\" repeats up to 10 times, so a column holds the list of its repetitions; read it whole, with \"element\": 1 and no \"component\" or \"group_element\"",
        ),
        (
            TableDefError::ParentOfSeveralNames {
                parent: "parties".into(),
                loops: vec!["p".into(), "q".into()],
            },
            "table \"parties\" above it anchors loops of several names (\"p\", \"q\"), whose ordinals count apart, so its reference column cannot tell its rows apart; anchor \"parties\" on loops of one name",
        ),
    ];
    for (reason, expected) in cases {
        let in_column = SpecError::BadTable {
            table: "claims".into(),
            column: Some("charge".into()),
            reason: reason.clone(),
        };
        assert_eq!(
            in_column.to_string(),
            format!("table \"claims\" column \"charge\": {expected}")
        );
        let in_table = SpecError::BadTable {
            table: "claims".into(),
            column: None,
            reason,
        };
        assert_eq!(
            in_table.to_string(),
            format!("table \"claims\": {expected}")
        );
        assert!(std::error::Error::source(&in_table).is_none());
    }
}

#[test]
fn table_names_lists_the_tables_in_spec_order() {
    let spec = Spec::builtin_835();
    let expected: Vec<String> = spec.tables().iter().map(|t| t.name.clone()).collect();
    assert!(!expected.is_empty());
    assert_eq!(spec.table_names(), expected);
}

#[test]
fn require_table_returns_the_table_or_the_error() {
    let spec = Spec::builtin_835();
    let default = spec.default_table().unwrap();
    assert_eq!(spec.require_table(default).unwrap().name, default);
    let error = spec.require_table("nope").unwrap_err();
    assert_eq!(error.name, "nope");
    assert_eq!(error.tables, spec.table_names());
}

#[test]
fn a_table_set_holds_the_declared_tables_then_the_automatic_ones() {
    let spec = Spec::builtin_835();
    let declared = spec.tables();
    let all = spec.tables_of(TableSet::All).unwrap();
    assert_eq!(spec.tables_of(TableSet::Declared).unwrap(), declared);
    assert_eq!(&all[..declared.len()], declared);
    assert_eq!(&all[declared.len()..], spec.automatic_tables().unwrap());
    let claims = spec.table_in(TableSet::All, "claims").unwrap();
    assert_eq!(claims, spec.table("claims"));
    assert_eq!(spec.table_in(TableSet::All, "nope").unwrap(), None);
}

#[test]
fn every_spec_ends_with_the_edges_table() {
    let spec = Spec::builtin_835();
    let (last, declared) = spec.tables().split_last().unwrap();
    assert_eq!(last.name, EDGES_TABLE);
    assert_eq!(last.kind, TableKind::Edges);
    let names: Vec<&str> = declared.iter().map(|t| t.name.as_str()).collect();
    let mut sorted = names.clone();
    sorted.sort_unstable();
    assert_eq!(names.len(), 5);
    assert_eq!(names, sorted);
    assert!(declared.iter().all(|t| t.kind == TableKind::Declared));

    let id = PackageId::parse("oxedi/views/005010/837/X222A1").unwrap();
    let claims = Builtin::get(&id).unwrap().loaded().unwrap().spec;
    let names: Vec<&str> = claims.tables().iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names, [EDGES_TABLE]);
}

#[test]
fn the_compat_spec_loads_with_its_table_on_two_loop_names_below_none() {
    let spec = compat().spec;
    let organizations = spec.table("rows_organizations").unwrap();
    assert!(spec.anchors_several_names(organizations));
    let at = (spec.tables().iter()).position(|table| table.name == "rows_organizations");
    assert!(spec.tables().iter().all(|table| table.parent != at));
}
