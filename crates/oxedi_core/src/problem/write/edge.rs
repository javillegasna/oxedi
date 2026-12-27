//! The text of what is wrong with a row of an `edges` table given to the
//! writer.

use std::fmt;

use crate::column::cut_quoted;
use crate::problem::text::{RowIndex, render_names};
use crate::spec::{EDGES_TABLE, EdgeColumn, EdgeKind, ROW_COLUMN};
use crate::write::EdgeFault;

impl fmt::Display for EdgeFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EdgeFault::Null { column } => write!(
                f,
                "column {:?} is null; an edge names its child and its parent: fill it, or drop \
                 the row",
                column.name()
            ),
            EdgeFault::NotAnOrdinal { column, value } => write!(
                f,
                "column {:?} is {value}; ordinals count from 1: write the instance's ordinal",
                column.name()
            ),
            EdgeFault::UnknownLoop { column, name } => write!(
                f,
                "column {:?} names loop {}, which the spec does not define: name one of its loops",
                column.name(),
                cut_quoted(name)
            ),
            EdgeFault::UnknownKind { value } => {
                write!(f, "column \"kind\" is {}; {Kinds}", cut_quoted(value))
            }
            EdgeFault::NotAParent {
                child,
                parent,
                parents,
            } => write!(
                f,
                "loop {child:?} does not sit in loop {parent:?} in the spec, {}",
                SitsIn(parents)
            ),
            EdgeFault::DuplicateChild {
                loop_name,
                ordinal,
                first,
            } => write!(
                f,
                "instance {loop_name:?}#{ordinal} already has its parent in {}; an instance has \
                 one parent: drop one of the rows",
                RowIndex(*first)
            ),
            EdgeFault::NoSuchRow {
                loop_name,
                ordinal,
                table,
            } => write!(
                f,
                "column {:?} names {loop_name:?}#{ordinal}, but table {table:?} has no row whose \
                 {ROW_COLUMN:?} is {ordinal}: give that row, drop the edge, or leave the edges \
                 table out",
                EdgeColumn::ParentOrdinal.name()
            ),
            EdgeFault::Contradicts {
                table,
                table_row,
                column,
                value,
                edges,
            } => write!(
                f,
                "lead table {table:?} {} to {column:?} {edges}, but its column {column:?} is \
                 {value}: make them agree, or leave the column empty to take the edges' value",
                RowIndex(*table_row)
            ),
            EdgeFault::PassedBy {
                table,
                table_row,
                column,
                value,
            } => write!(
                f,
                "lead table {table:?} {} through no {column:?}, but its column {column:?} is \
                 {value}: make them agree, or leave the column empty",
                RowIndex(*table_row)
            ),
        }
    }
}

/// A fault with the `edges` row it is about. A contradiction is the fault of
/// a chain of edges that starts at the row (`the edges from table "edges"
/// row index 9 lead …`); the others follow the row and a colon.
pub(super) struct AtRow<'a>(pub(super) usize, pub(super) &'a EdgeFault);

impl fmt::Display for AtRow<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self(row, fault) = *self;
        match fault {
            EdgeFault::Contradicts { .. } | EdgeFault::PassedBy { .. } => write!(
                f,
                "the edges from table {EDGES_TABLE:?} {} {fault}",
                RowIndex(row)
            ),
            EdgeFault::Null { .. }
            | EdgeFault::NotAnOrdinal { .. }
            | EdgeFault::UnknownLoop { .. }
            | EdgeFault::UnknownKind { .. }
            | EdgeFault::NotAParent { .. }
            | EdgeFault::DuplicateChild { .. }
            | EdgeFault::NoSuchRow { .. } => {
                write!(f, "table {EDGES_TABLE:?} {}: {fault}", RowIndex(row))
            }
        }
    }
}

/// The columns of the `edges` table: `"child_loop", …, "kind"`.
pub(super) struct EdgeColumns;

impl fmt::Display for EdgeColumns {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&render_names(&EdgeColumn::ALL.map(EdgeColumn::name)))
    }
}

/// The kinds an edge may have and what to write: `the only kind is
/// "nesting": write "nesting"`.
struct Kinds;

impl fmt::Display for Kinds {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let names = EdgeKind::ALL.map(EdgeKind::name);
        match names.as_slice() {
            [only] => write!(f, "the only kind is {only:?}: write {only:?}"),
            names => write!(
                f,
                "the kinds are {}: write one of them",
                render_names(names)
            ),
        }
    }
}

/// Where the spec puts a child's loop instead: `only in "2100": name the
/// instance it sits in`, or that a top-level loop sits in none.
struct SitsIn<'a>(&'a [String]);

impl fmt::Display for SitsIn<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.0.is_empty() {
            f.write_str("which puts it in no loop: drop the row")
        } else {
            write!(
                f,
                "only in {}: name the instance it sits in",
                render_names(self.0)
            )
        }
    }
}
