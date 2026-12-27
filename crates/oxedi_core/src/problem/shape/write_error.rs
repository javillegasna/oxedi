//! The shape of a write error.

use super::{Place, Problem};
use crate::spec::{EDGES_TABLE, EdgeColumn};
use crate::write::{EdgeFault, WriteError};

problem!(WriteError [Plan, UnknownTable, MixedTables, SeveralInterchanges, UnknownColumn, ColumnType, SameDelimiter, DelimiterNotAllowed, NoRepetition, Unreadable, Findings, EdgesColumnMissing, Edge] this => {
        match this {
            WriteError::UnknownTable(unknown) => Place::Cell {
                table: &unknown.name,
                row: None,
                column: None,
            },
            WriteError::MixedTables {
                automatic: table, ..
            }
            | WriteError::SeveralInterchanges { table, .. } => Place::Cell {
                table,
                row: None,
                column: None,
            },
            WriteError::UnknownColumn(unknown) => Place::Cell {
                table: &unknown.table,
                row: None,
                column: Some(&unknown.column),
            },
            WriteError::ColumnType { table, column, .. } => Place::Cell {
                table,
                row: None,
                column: Some(column),
            },
            WriteError::Unreadable(error) => error.place(),
            WriteError::EdgesColumnMissing { column } => Place::Cell {
                table: EDGES_TABLE,
                row: None,
                column: Some(column.name()),
            },
            WriteError::Edge { row, fault } => Place::Cell {
                table: EDGES_TABLE,
                row: Some(*row),
                column: fault_column(fault).map(EdgeColumn::name),
            },
            WriteError::Plan(_)
            | WriteError::SameDelimiter { .. }
            | WriteError::DelimiterNotAllowed { .. }
            | WriteError::NoRepetition { .. }
            | WriteError::Findings(_) => Place::Nowhere,
        }
});

/// The column of the `edges` row a fault is about; none when the row as a
/// whole is at fault.
fn fault_column(fault: &EdgeFault) -> Option<EdgeColumn> {
    match fault {
        EdgeFault::Null { column }
        | EdgeFault::NotAnOrdinal { column, .. }
        | EdgeFault::UnknownLoop { column, .. } => Some(*column),
        EdgeFault::NoSuchRow { .. } => Some(EdgeColumn::ParentOrdinal),
        EdgeFault::UnknownKind { .. } => Some(EdgeColumn::Kind),
        EdgeFault::NotAParent { .. } => Some(EdgeColumn::ParentLoop),
        EdgeFault::DuplicateChild { .. }
        | EdgeFault::Contradicts { .. }
        | EdgeFault::PassedBy { .. } => None,
    }
}
