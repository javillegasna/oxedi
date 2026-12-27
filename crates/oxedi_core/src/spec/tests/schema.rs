//! The schema of a spec's tables, known without a file.

use crate::column::NestedType;
use crate::spec::test_support::{builtin, patched, spec, two_names, two_parents_with};
use crate::spec::{
    ColumnSchema, EdgeKind, Spec, edges_table, require_column, spec_schema, table_columns,
    table_schema,
};
use crate::spec_load::Version;
use crate::value::ColumnType;

const INDEX: ColumnType = ColumnType::Int64 { scale: 0 };

fn column(name: &str, kind: ColumnType, parent: Option<&str>) -> ColumnSchema {
    ColumnSchema {
        name: name.to_string(),
        kind: kind.into(),
        parent: parent.map(str::to_string),
    }
}

#[test]
fn reference_columns_name_the_table_they_point_at() {
    let schema = spec_schema(&spec());
    let lines = schema.iter().find(|table| table.name == "lines").unwrap();
    assert_eq!(
        lines.columns,
        vec![
            column("row", INDEX, None),
            column("segment", INDEX, None),
            column("head", INDEX, Some("heads")),
            column("claim", INDEX, Some("claims")),
            column("code", ColumnType::Binary, None),
            column("date", ColumnType::Date32, None),
            column("time", ColumnType::Time32, None),
        ]
    );
    let heads = schema.iter().find(|table| table.name == "heads").unwrap();
    assert!(heads.columns.iter().all(|column| column.parent.is_none()));
}

#[test]
fn an_automatic_table_refers_to_each_automatic_table_above_it() {
    let five = builtin(Version::V5010);
    let automatic = five.spec.automatic_tables().unwrap();
    let claim = automatic.iter().find(|table| table.name == "2100").unwrap();
    let schema = table_schema(&five.spec, claim);
    let references: Vec<(&str, Option<&str>)> = (schema.columns.iter().take(6))
        .map(|column| (column.name.as_str(), column.parent.as_deref()))
        .collect();
    assert_eq!(
        references,
        vec![
            ("row", None),
            ("segment", None),
            ("interchange", Some("interchange")),
            ("group", Some("group")),
            ("transaction", Some("transaction")),
            ("2000", Some("2000")),
        ]
    );
    assert_eq!(schema.columns.len(), 6 + claim.columns.len());
}

#[test]
fn the_edges_table_has_its_five_columns() {
    let schema = table_schema(&spec(), &edges_table());
    assert_eq!(schema.name, "edges");
    let names: Vec<&str> = schema.columns.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "child_loop",
            "child_ordinal",
            "parent_loop",
            "parent_ordinal",
            "kind"
        ]
    );
    let kinds: Vec<ColumnType> = schema
        .columns
        .iter()
        .map(|c| c.kind.scalar().unwrap())
        .collect();
    assert_eq!(
        kinds,
        [
            ColumnType::Binary,
            INDEX,
            ColumnType::Binary,
            INDEX,
            ColumnType::Binary
        ]
    );
    assert!(schema.columns.iter().all(|c| c.parent.is_none()));
}

#[test]
fn an_edge_kind_reads_back_only_from_its_own_spelling() {
    assert_eq!(EdgeKind::from_name(b"nesting"), Some(EdgeKind::Nesting));
    assert_eq!(EdgeKind::from_name(b"Nesting"), None);
    assert_eq!(EdgeKind::Nesting.name(), "nesting");
    for kind in EdgeKind::ALL {
        let code = usize::try_from(kind.code()).unwrap();
        assert_eq!(EdgeKind::ALL[code], kind);
    }
}

#[test]
fn the_tables_come_in_spec_order_with_their_columns() {
    let spec = spec();
    let schema = spec_schema(&spec);
    let names: Vec<&str> = schema.iter().map(|table| table.name.as_str()).collect();
    assert_eq!(names, ["adjustments", "claims", "heads", "lines", "edges"]);
    for (table, def) in schema.iter().zip(spec.tables()) {
        let pairs: Vec<(String, NestedType)> = table
            .columns
            .iter()
            .map(|column| (column.name.clone(), column.kind.clone()))
            .collect();
        assert_eq!(pairs, table_columns(&spec, def));
    }
}

#[test]
fn a_patched_column_takes_its_element_type() {
    let spec = patched(
        &builtin(Version::V5010),
        r#"{"tables":{"payments":{"columns":{"check_date":{"segment":"BPR","element":16}}}}}"#,
    )
    .unwrap();
    let schema = spec_schema(&spec);
    let payments = schema
        .iter()
        .find(|table| table.name == "payments")
        .unwrap();
    let check_date = payments
        .columns
        .iter()
        .find(|column| column.name == "check_date")
        .unwrap();
    assert_eq!(check_date, &column("check_date", ColumnType::Date32, None));
}

fn two_columns() -> Vec<(String, NestedType)> {
    vec![
        ("row".to_owned(), INDEX.into()),
        ("claim_id".to_owned(), ColumnType::Binary.into()),
    ]
}

#[test]
fn a_table_on_loops_of_several_names_has_a_loop_column_after_row() {
    let spec = two_names();
    let parties = spec.table("parties").unwrap();
    assert!(spec.anchors_several_names(parties));
    let names: Vec<String> = table_schema(&spec, parties)
        .columns
        .into_iter()
        .map(|column| column.name)
        .collect();
    assert_eq!(names, ["row", "loop", "segment"]);
}

#[test]
fn copies_of_one_loop_name_and_a_segment_anchor_have_no_loop_column() {
    let copies = two_parents_with(r#","tables":{"claims":{"loops":["claim"]}}"#);
    assert!(!copies.anchors_several_names(copies.table("claims").unwrap()));
    let segment = spec();
    assert!(!segment.anchors_several_names(segment.table("adjustments").unwrap()));
}

#[test]
fn the_835_tables_have_no_loop_column() {
    for spec in [Spec::builtin_835(), Spec::builtin_835_4010()] {
        for table in spec_schema(&spec) {
            assert!(
                table.columns.iter().all(|column| column.name != "loop"),
                "{} {}",
                spec.name(),
                table.name
            );
        }
    }
}

#[test]
fn require_column_returns_the_position_and_type() {
    assert_eq!(
        require_column("claims", &two_columns(), "claim_id"),
        Ok((1, ColumnType::Binary.into()))
    );
}

#[test]
fn require_column_names_every_column_in_schema_order() {
    let error = require_column("claims", &two_columns(), "nope").unwrap_err();
    assert_eq!(error.table, "claims");
    assert_eq!(error.column, "nope");
    assert_eq!(error.columns, ["row", "claim_id"]);
}

#[test]
fn table_def_require_column_lists_the_declared_columns() {
    let spec = Spec::builtin_835();
    let table = spec.table(spec.default_table().unwrap()).unwrap();
    let declared: Vec<&str> = table
        .columns
        .iter()
        .map(|(name, _)| name.as_str())
        .collect();
    let error = table.require_column("nope").unwrap_err();
    assert_eq!(error.table, table.name);
    assert_eq!(error.column, "nope");
    assert_eq!(error.columns, declared);
    assert!(table.require_column(declared[0]).is_ok());
}
