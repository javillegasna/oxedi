//! The writer on an `edges` table given with the tables: the edges a file
//! reads into write the same bytes, coded as read or as plain text, a
//! reference column left empty takes its value from them, and a malformed
//! edge is refused with the first faulty row.

mod common;

use oxedi_core::column::{Cell, Table, Tables};
use oxedi_core::spec::{EDGES_TABLE, EdgeColumn, Spec};
use oxedi_core::value::ColumnType;
use oxedi_core::write::{EdgeFault, Envelope, Finding, WriteError, write, write_with_findings};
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
            expected: ColumnType::Int64 { scale: 0 }.into(),
            found: ColumnType::Binary.into(),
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
fn the_checks_run_in_order_each_reporting_its_first_fault() {
    // Row 9 contradicts its service's claim column, and row 12 has an
    // unknown kind: the cells are checked first, so row 12 is refused.
    let error = refused(|rows| {
        set(rows, 9, EdgeColumn::ParentOrdinal, Cell::Int64(1));
        set(rows, 12, EdgeColumn::Kind, Cell::Binary(b"sibling"));
    });
    let fault = EdgeFault::UnknownKind {
        value: b"sibling".to_vec(),
    };
    assert_eq!(error, edge(12, fault));
    // Row 9 names a claim the tables lack, and row 6 contradicts: the rows
    // named are checked before the reference columns, so row 9 is refused.
    let error = refused(|rows| {
        set(rows, 6, EdgeColumn::ParentOrdinal, Cell::Int64(2));
        set(rows, 9, EdgeColumn::ParentOrdinal, Cell::Int64(7));
    });
    let fault = EdgeFault::NoSuchRow {
        loop_name: "2100".into(),
        ordinal: 7,
        table: "claims".into(),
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

#[test]
fn an_edge_whose_child_row_is_not_given_is_left_out() {
    let (spec, tables) = read();
    let edited = with_edges(&tables, |rows| {
        set(rows, 9, EdgeColumn::ChildOrdinal, Cell::Int64(7));
    });
    let without = with_edges(&tables, |rows| {
        rows.remove(9);
    });
    let written = write(&spec, &without, &envelope());
    assert!(written.is_ok());
    assert_eq!(write(&spec, &edited, &envelope()), written);
}

#[test]
fn an_edge_naming_a_parent_row_that_does_not_exist_is_refused() {
    let error = refused(|rows| set(rows, 9, EdgeColumn::ParentOrdinal, Cell::Int64(7)));
    let fault = EdgeFault::NoSuchRow {
        loop_name: "2100".into(),
        ordinal: 7,
        table: "claims".into(),
    };
    assert_eq!(error, edge(9, fault));
}

#[test]
fn an_edge_contradicting_an_ancestor_column_is_refused() {
    let error = refused(|rows| set(rows, 9, EdgeColumn::ParentOrdinal, Cell::Int64(1)));
    let fault = EdgeFault::Contradicts {
        table: "services".into(),
        table_row: 2,
        column: "claim".into(),
        value: 2,
        edges: 1,
    };
    assert_eq!(error, edge(9, fault));
    // A claim's payment is two edges up, through the `2000` loop no table
    // holds: the claim's own edge is the one refused.
    let (spec, tables) = read();
    let moved = with_cell(&tables, ("claims", "payment"), Cell::Int64(2), |row| {
        row == 0
    });
    let fault = EdgeFault::Contradicts {
        table: "claims".into(),
        table_row: 0,
        column: "payment".into(),
        value: 2,
        edges: 1,
    };
    assert_eq!(write(&spec, &moved, &envelope()), Err(edge(5, fault)));
}

#[test]
fn a_row_with_its_reference_and_no_edge_writes() {
    let (spec, tables) = read();
    let without = with_edges(&tables, |rows| {
        rows.remove(12);
    });
    let written = write(&spec, &tables, &envelope());
    assert!(written.is_ok());
    assert_eq!(write(&spec, &without, &envelope()), written);
}

/// The `int64` cell of `column` at `row` of `table`.
fn int(table: &Table, column: &str, row: usize) -> Option<i64> {
    match table.column(column)?.get(row)? {
        Cell::Int64(value) => Some(value),
        _ => None,
    }
}

/// `tables` rebuilt row by row: `edit` may change a row's cells, and the
/// row is kept when it returns true.
fn rebuilt(tables: &Tables, edit: impl Fn(&Table, usize, &mut [Cell<'_>]) -> bool) -> Tables {
    let keep = |table: &Table| {
        let columns = table.columns().iter().cloned();
        let mut kept = Table::with_columns(table.name(), columns);
        for row in 0..table.len() {
            let mut cells: Vec<Cell<'_>> = (table.columns().iter())
                .map(|(_, data)| data.get(row).expect("a cell per row"))
                .collect();
            if edit(table, row, &mut cells) {
                kept.push_row(&cells).expect("the copied row fits");
            }
        }
        kept
    };
    Tables::new(tables.iter().map(keep).collect())
}

/// `tables` with `cell` in column `at.1` of table `at.0`, in the rows `rows`
/// picks by their 0-based position.
fn with_cell(
    tables: &Tables,
    at: (&str, &str),
    cell: Cell<'static>,
    rows: impl Fn(usize) -> bool,
) -> Tables {
    let (name, column) = at;
    rebuilt(tables, |table, row, cells| {
        let position = (table.columns().iter()).position(|(each, _)| each == column);
        let slot = position.and_then(|position| cells.get_mut(position));
        if let (true, Some(slot)) = (table.name() == name && rows(row), slot) {
            *slot = cell;
        }
        true
    })
}

/// `tables` without the rows `dropped` picks.
fn without_rows(tables: &Tables, dropped: impl Fn(&Table, usize) -> bool) -> Tables {
    rebuilt(tables, |table, row, _| !dropped(table, row))
}

/// Whether `row` of `table` is claim 2 or a service or adjustment of it.
fn of_claim_two(table: &Table, row: usize) -> bool {
    match table.name() {
        "claims" => int(table, "row", row) == Some(2),
        "services" | "adjustments" => int(table, "claim", row) == Some(2),
        _ => false,
    }
}

/// Whether `row` of `table` is the edge of `2100`#2 or of `2110`#3, the
/// claim 2 and its one service.
fn edge_of_claim_two(table: &Table, row: usize) -> bool {
    let child = |column: EdgeColumn| table.column(column.name())?.get(row);
    let named = (
        child(EdgeColumn::ChildLoop),
        child(EdgeColumn::ChildOrdinal),
    );
    table.name() == EDGES_TABLE
        && matches!(
            named,
            (Some(Cell::Binary(b"2100")), Some(Cell::Int64(2)))
                | (Some(Cell::Binary(b"2110")), Some(Cell::Int64(3)))
        )
}

#[test]
fn a_claim_dropped_with_its_edges_writes() {
    let (spec, tables) = read();
    let dropped = without_rows(&tables, |table, row| {
        of_claim_two(table, row) || edge_of_claim_two(table, row)
    });
    assert_eq!(dropped.get(EDGES_TABLE).map(Table::len), Some(12));
    // The payment's total still counts the dropped claim, so the file is
    // written with that finding only; an edge fault would refuse it instead.
    let written = write_with_findings(&spec, &dropped, &envelope());
    let Ok((_, findings)) = &written else {
        panic!("written with its findings: {written:?}");
    };
    let found: Vec<String> = findings.iter().map(ToString::to_string).collect();
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].starts_with("table \"payments\" row index 0 column \"total_payment_amount\": SNIP 3 · balancing rule \"transaction_balance\""),
        "{found:#?}"
    );
    let whole = without_rows(&tables, of_claim_two);
    assert_eq!(whole.get(EDGES_TABLE).map(Table::len), Some(14));
    assert_eq!(write_with_findings(&spec, &whole, &envelope()), written);
}

#[test]
fn a_parent_row_dropped_under_its_child_rows_is_refused() {
    let (spec, tables) = read();
    let dropped = without_rows(&tables, |table, row| {
        table.name() == "claims" && int(table, "row", row) == Some(2)
    });
    let fault = EdgeFault::NoSuchRow {
        loop_name: "2100".into(),
        ordinal: 2,
        table: "claims".into(),
    };
    assert_eq!(write(&spec, &dropped, &envelope()), Err(edge(9, fault)));
}

#[test]
fn a_payment_dropped_with_its_rows_writes_with_the_edges_whole() {
    let (spec, tables) = read();
    let of_payment_one = |table: &Table, row| {
        let column = if table.name() == "payments" {
            "row"
        } else {
            "payment"
        };
        int(table, column, row) == Some(1)
    };
    let dropped = without_rows(&tables, of_payment_one);
    assert_eq!(dropped.get(EDGES_TABLE).map(Table::len), Some(14));
    let written = write_with_findings(&spec, &dropped, &envelope());
    assert!(written.is_ok());
    let mut without = dropped.clone();
    assert!(without.remove(EDGES_TABLE).is_some());
    assert_eq!(write_with_findings(&spec, &without, &envelope()), written);
}

#[test]
fn a_reference_left_empty_takes_its_value_from_the_edges() {
    let (spec, tables) = read();
    let written = write(&spec, &tables, &envelope());
    assert!(written.is_ok());
    let emptied = with_cell(&tables, ("services", "claim"), Cell::Null, |_| true);
    assert_eq!(write(&spec, &emptied, &envelope()), written);
    let mut without = emptied.clone();
    assert!(without.remove(EDGES_TABLE).is_some());
    let Err(WriteError::Findings(findings)) = write(&spec, &without, &envelope()) else {
        panic!("without edges the services have no claim");
    };
    let missing: Vec<Finding> = (0..4)
        .map(|row| Finding::MissingParent {
            table: "services".into(),
            row,
            column: "claim".into(),
            value: None,
            parent: "claims".into(),
        })
        .collect();
    let parents: Vec<Finding> = (findings.into_iter())
        .filter(|finding| matches!(finding, Finding::MissingParent { .. }))
        .collect();
    assert_eq!(parents, missing);
}

#[test]
fn a_reference_to_a_table_several_edges_up_left_empty_takes_its_value_from_them() {
    let (spec, tables) = read();
    let written = write(&spec, &tables, &envelope());
    assert!(written.is_ok());
    // A service's payment is three edges up, through its claim and the
    // `2000` loop no table holds.
    let emptied = with_cell(&tables, ("services", "payment"), Cell::Null, |_| true);
    assert_eq!(write(&spec, &emptied, &envelope()), written);
}
