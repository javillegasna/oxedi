//! The writer on an `edges` table given with the tables: the edges a file
//! reads into write the same bytes, coded as read or as plain text, and a
//! malformed edge is refused with the first faulty row.

mod common;

use oxedi_core::column::{Cell, Table, Tables};
use oxedi_core::spec::{EDGES_TABLE, EdgeColumn, Spec};
use oxedi_core::value::ColumnType;
use oxedi_core::write::{EdgeFault, Envelope, WriteError, write};
use oxedi_core::{document::Document, process::Processor};
use sha2::{Digest, Sha256};

const FILE: &str = "balanced_5010_sample.txt";

/// The envelope the written bytes of `golden/write/written.sha256.txt` are
/// pinned under.
fn envelope() -> Envelope {
    Envelope::new("ZZ", "SENDER", "ZZ", "RECEIVER", 19_723, 45_000)
}

/// The 5010 built-in and the tables the balanced sample reads into; its
/// edges by position: 5 `2100`#1 in `2000`#1, 6 `2110`#1 in `2100`#1,
/// 9 `2110`#3 in `2100`#2, 12 `2110`#4 in `2100`#3, 14 rows in all.
fn read() -> (Spec, Tables) {
    let spec = Spec::builtin_835();
    let bytes = common::load_fixture(FILE);
    let document = Document::parse(&bytes).expect("the sample has an ISA");
    let tables = Processor::run(&spec, &document, None).0;
    (spec, tables)
}

/// An edge's cells, in the order of [`EdgeColumn::ALL`].
type Row<'a> = [Cell<'a>; 5];

/// The tables with `edges` rebuilt as plain text and integer columns, from
/// the edges as read passed through `edit`.
fn with_edges<'a>(tables: &'a Tables, edit: impl FnOnce(&mut Vec<Row<'a>>)) -> Tables {
    let read = tables.get(EDGES_TABLE).expect("every spec lists edges");
    let cell = |row, column: EdgeColumn| read.column(column.name())?.get(row);
    let mut rows: Vec<Row<'a>> = (0..read.len())
        .map(|row| EdgeColumn::ALL.map(|column| cell(row, column).expect("a cell per column")))
        .collect();
    edit(&mut rows);
    let columns = EdgeColumn::ALL.map(|column| (column.name().to_owned(), column.kind()));
    let mut edges = Table::new(EDGES_TABLE, columns);
    for row in &rows {
        edges.push_row(row).expect("each cell fits its column");
    }
    let others = tables.iter().filter(|table| table.name() != EDGES_TABLE);
    Tables::new(others.cloned().chain([edges]).collect())
}

/// Sets one cell of the edge at `row`.
fn set<'a>(rows: &mut [Row<'a>], row: usize, column: EdgeColumn, value: Cell<'a>) {
    let at = EdgeColumn::ALL.iter().position(|&each| each == column);
    let cell = at.and_then(|at| rows.get_mut(row)?.get_mut(at));
    *cell.expect("the sample has that edge") = value;
}

/// The error writing the tables with the edited edges gives.
fn refused(edit: impl for<'a> FnOnce(&mut Vec<Row<'a>>)) -> WriteError {
    let (spec, tables) = read();
    match write(&spec, &with_edges(&tables, edit), &envelope()) {
        Ok(_) => panic!("the edited edges are refused"),
        Err(error) => error,
    }
}

fn edge(row: usize, fault: EdgeFault) -> WriteError {
    WriteError::Edge { row, fault }
}

#[test]
fn edges_read_with_the_file_write_the_same_bytes() {
    let (spec, tables) = read();
    let written = write(&spec, &tables, &envelope()).expect("the sample writes");
    let mut without = tables.clone();
    assert!(without.remove(EDGES_TABLE).is_some());
    assert_eq!(write(&spec, &without, &envelope()), Ok(written.clone()));
    let plain = with_edges(&tables, |_| {});
    assert_eq!(write(&spec, &plain, &envelope()), Ok(written.clone()));
    let hex: String = Sha256::digest(&written)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let pins = include_str!("golden/write/written.sha256.txt");
    assert!(pins.lines().any(|line| line == format!("{FILE} {hex}")));
}

#[test]
fn an_edges_column_of_another_type_is_refused() {
    let (spec, tables) = read();
    let columns = EdgeColumn::ALL.map(|column| (column.name().to_owned(), ColumnType::Binary));
    let others = tables.iter().filter(|table| table.name() != EDGES_TABLE);
    let edges = Table::new(EDGES_TABLE, columns);
    let given = Tables::new(others.cloned().chain([edges]).collect());
    assert_eq!(
        write(&spec, &given, &envelope()),
        Err(WriteError::ColumnType {
            table: EDGES_TABLE.into(),
            column: EdgeColumn::ChildOrdinal.name().into(),
            expected: ColumnType::Int64 { scale: 0 },
            found: ColumnType::Binary,
        })
    );
}

#[test]
fn an_edge_naming_an_unknown_loop_is_refused() {
    let error = refused(|rows| set(rows, 6, EdgeColumn::ChildLoop, Cell::Binary(b"2999")));
    let fault = EdgeFault::UnknownLoop {
        column: EdgeColumn::ChildLoop,
        name: b"2999".to_vec(),
    };
    assert_eq!(error, edge(6, fault));
}

#[test]
fn an_edge_with_an_empty_cell_is_refused() {
    let error = refused(|rows| set(rows, 5, EdgeColumn::ParentOrdinal, Cell::Null));
    let fault = EdgeFault::Null {
        column: EdgeColumn::ParentOrdinal,
    };
    assert_eq!(error, edge(5, fault));
}

#[test]
fn an_ordinal_below_one_is_refused() {
    let error = refused(|rows| set(rows, 6, EdgeColumn::ChildOrdinal, Cell::Int64(0)));
    let fault = EdgeFault::NotAnOrdinal {
        column: EdgeColumn::ChildOrdinal,
        value: 0,
    };
    assert_eq!(error, edge(6, fault));
}

#[test]
fn an_unknown_kind_is_refused() {
    let error = refused(|rows| set(rows, 0, EdgeColumn::Kind, Cell::Binary(b"sibling")));
    let fault = EdgeFault::UnknownKind {
        value: b"sibling".to_vec(),
    };
    assert_eq!(error, edge(0, fault));
}

#[test]
fn an_edge_to_a_loop_that_cannot_hold_its_child_is_refused() {
    let error = refused(|rows| {
        set(
            rows,
            6,
            EdgeColumn::ParentLoop,
            Cell::Binary(b"transaction"),
        )
    });
    let fault = EdgeFault::NotAParent {
        child: "2110".into(),
        parent: "transaction".into(),
        parents: vec!["2100".into()],
    };
    assert_eq!(error, edge(6, fault));
}

#[test]
fn an_instance_with_two_parents_is_refused() {
    let error = refused(|rows| {
        rows.push([
            Cell::Binary(b"2110"),
            Cell::Int64(1),
            Cell::Binary(b"2100"),
            Cell::Int64(2),
            Cell::Binary(b"nesting"),
        ]);
    });
    let fault = EdgeFault::DuplicateChild {
        loop_name: "2110".into(),
        ordinal: 1,
        first: 6,
    };
    assert_eq!(error, edge(14, fault));
}

#[test]
fn the_first_faulty_row_is_the_one_refused() {
    let error = refused(|rows| {
        set(rows, 12, EdgeColumn::Kind, Cell::Binary(b"sibling"));
        set(rows, 9, EdgeColumn::ChildOrdinal, Cell::Int64(1));
    });
    let fault = EdgeFault::DuplicateChild {
        loop_name: "2110".into(),
        ordinal: 1,
        first: 6,
    };
    assert_eq!(error, edge(9, fault));
}

#[test]
fn an_edges_table_without_a_column_is_refused_naming_it() {
    let (spec, tables) = read();
    let mut given = tables.clone();
    let read = given.remove(EDGES_TABLE).expect("every spec lists edges");
    let kept = (read.columns().iter())
        .filter(|(name, _)| name != EdgeColumn::Kind.name())
        .cloned();
    let without_kind = Table::with_columns(EDGES_TABLE, kept);
    let given = Tables::new(given.iter().cloned().chain([without_kind]).collect());
    assert_eq!(
        write(&spec, &given, &envelope()),
        Err(WriteError::EdgesColumnMissing {
            column: EdgeColumn::Kind
        })
    );
}
