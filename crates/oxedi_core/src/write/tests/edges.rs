//! The parent a read `edges` table gives an instance, and the edges kept
//! for the rows the tables hold and for the loops no table holds above them.

use crate::column::{Cell, Table, Tables};
use crate::document::Document;
use crate::process::Processor;
use crate::spec::{EDGES_TABLE, EdgeColumn, ROW_COLUMN, Spec};
use crate::value::ColumnType;
use crate::write::data::bind;
use crate::write::edges::read_edges;
use crate::write::written::WrittenTables;

/// Edges `(child, ordinal, parent, parent ordinal)` as a plain table.
fn edges(rows: &[(&str, i64, &str, i64)]) -> Table {
    let columns = EdgeColumn::ALL.map(|column| (column.name().to_owned(), column.kind()));
    let mut table = Table::new(EDGES_TABLE, columns);
    for &(child, ordinal, parent, parent_ordinal) in rows {
        let row = [
            Cell::Binary(child.as_bytes()),
            Cell::Int64(ordinal),
            Cell::Binary(parent.as_bytes()),
            Cell::Int64(parent_ordinal),
            Cell::Binary(b"nesting"),
        ];
        assert_eq!(table.push_row(&row), Ok(()));
    }
    table
}

#[test]
fn an_instance_finds_its_parent_and_the_row_of_its_edge() {
    let spec = Spec::builtin_835();
    let table = edges(&[
        ("2100", 1, "2000", 1),
        ("2110", 2, "2100", 1),
        ("2110", 1, "2100", 1),
    ]);
    let id = |name| spec.loop_id(name).expect("the 835 defines it");
    let Ok(Some(lineage)) = read_edges(&spec, &Tables::new(vec![table])) else {
        panic!("the edges are well formed");
    };
    assert_eq!(lineage.parent(id("2110"), 1), Some((id("2100"), 1, 2)));
    assert_eq!(lineage.parent(id("2110"), 2), Some((id("2100"), 1, 1)));
    assert_eq!(lineage.parent(id("2100"), 1), Some((id("2000"), 1, 0)));
    assert_eq!(lineage.parent(id("2110"), 3), None);
    assert_eq!(lineage.parent(id("2000"), 1), None);
}

#[test]
fn an_edge_whose_child_row_is_not_given_is_left_out() {
    let spec = Spec::builtin_835();
    let first_row = |name: &str| {
        let mut table = Table::new(
            name,
            [(ROW_COLUMN.to_owned(), ColumnType::Int64 { scale: 0 })],
        );
        assert_eq!(table.push_row(&[Cell::Int64(1)]), Ok(()));
        table
    };
    let given = edges(&[
        ("2100", 1, "2000", 1),
        ("2110", 2, "2100", 1),
        ("2110", 1, "2100", 1),
    ]);
    let tables = Tables::new(vec![first_row("claims"), first_row("services"), given]);
    let id = |name| spec.loop_id(name).expect("the 835 defines it");
    let Ok((_, Some(lineage))) = bind(WrittenTables::declared(&spec), &tables) else {
        panic!("the edges name rows the tables hold");
    };
    assert_eq!(lineage.parent(id("2110"), 1), Some((id("2100"), 1, 2)));
    assert_eq!(lineage.parent(id("2100"), 1), Some((id("2000"), 1, 0)));
    assert_eq!(lineage.parent(id("2110"), 2), None);
}

#[test]
fn a_loop_no_table_holds_keeps_the_edge_its_children_climb_through() {
    let spec = Spec::builtin_835();
    let bytes = include_bytes!("../../../tests/fixtures/balanced_5010_sample.txt");
    let Ok(document) = Document::parse(bytes) else {
        panic!("the sample has an ISA");
    };
    let (tables, _) = Processor::run(&spec, &document, None);
    let id = |name| spec.loop_id(name).expect("the 835 defines it");
    let Ok((_, Some(lineage))) = bind(WrittenTables::declared(&spec), &tables) else {
        panic!("the edges as read are kept");
    };
    assert_eq!(
        lineage.parent(id("2000"), 1),
        Some((id("transaction"), 1, 4))
    );
    assert_eq!(
        lineage.parent(id("group"), 1),
        Some((id("interchange"), 1, 0))
    );
    assert_eq!(lineage.parent(id("1000A"), 1), None);
}
