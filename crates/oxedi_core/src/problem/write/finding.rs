//! The text of where a value came from, of the findings about written tables
//! and of the errors that stop a write.

use std::fmt;

use crate::delimiters::{HeaderPositions, ISA_ID};
use crate::message::Quoted;
use crate::problem::text::{Counted, RowIndex, RowValue, role_phrase};
use crate::spec::EDGES_TABLE;
use crate::write::{Finding, ValueOrigin, WriteError};

use super::edge::{AtRow, EdgeColumns};
use super::wording::{Numbered, ReadBackOrigin, Reference};

impl fmt::Display for ValueOrigin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ValueOrigin::Cell { table, row, column } => {
                write!(f, "table {table:?} {} column {column:?}", RowIndex(*row))
            }
            ValueOrigin::Row { table, row } => write!(f, "table {table:?} {}", RowIndex(*row)),
            ValueOrigin::Envelope { field } => write!(f, "envelope field {:?}", field.name()),
        }
    }
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Finding::DelimiterInValue {
                origin,
                place,
                value,
                delimiter,
                role,
            } => write!(
                f,
                "{origin} writes {place} with {}, which holds the {} {}; a value cannot \
                 hold the interchange's delimiters",
                Quoted(value),
                role_phrase(*role),
                Quoted(&[*delimiter])
            ),
            Finding::NoEnvelopeRow { table } => write!(
                f,
                "table {table:?} is not given or has no rows, so the file has no loop {table:?}: \
                 give it a row per instance of the loop, as reading does"
            ),
            Finding::MissingParent {
                table,
                row,
                column,
                value,
                parent,
            } => write!(
                f,
                "table {table:?} {} column {column:?} {}, so the row has no place in the file",
                RowIndex(*row),
                Reference(*value, parent)
            ),
            Finding::MismatchedReference {
                table,
                row,
                column,
                value,
                through,
                parent,
                parent_row,
                expected,
            } => write!(
                f,
                "table {table:?} {} column {column:?} is {value}, but the row it belongs to by \
                 column {through:?}, {} of table {parent:?}, has {column:?} {expected}",
                RowIndex(*row),
                RowIndex(*parent_row)
            ),
            Finding::DuplicateRowNumber {
                table,
                row,
                value,
                first,
            } => write!(
                f,
                "table {table:?} {} carries {}, which {} already carries; references to it are \
                 ambiguous",
                RowIndex(*row),
                RowValue(*value),
                RowIndex(*first)
            ),
            Finding::OutOfOrder {
                table,
                row,
                column,
                value,
                previous,
            } => write!(
                f,
                "table {table:?} {} (column {column:?} = {value}) is written after {}; the rows \
                 of one parent must be together and in their parents' order",
                RowIndex(*row),
                RowIndex(*previous)
            ),
            Finding::NotWritable {
                origin,
                place,
                value,
                reason,
            } => write!(
                f,
                "{origin} holds {value}, which {place} cannot hold: {reason}"
            ),
            Finding::ReadBack { origin, diagnostic } => {
                write!(f, "{}: {diagnostic}", ReadBackOrigin(origin.as_ref()))
            }
        }
    }
}

impl fmt::Display for WriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WriteError::Plan(error) => write!(f, "{error}"),
            WriteError::UnknownTable(error) => write!(f, "{error}"),
            WriteError::MixedTables {
                declared,
                automatic,
            } => write!(
                f,
                "table {declared:?} is declared by the spec and table {automatic:?} is an automatic \
                 table, and a write reads one set or the other: leave out the automatic tables, or \
                 the declared ones"
            ),
            WriteError::SeveralInterchanges { table, rows } => write!(
                f,
                "table {table:?} has {rows} rows, and a write makes one interchange: write the \
                 rows of each interchange on their own"
            ),
            WriteError::UnknownColumn(error) => write!(f, "{error}"),
            WriteError::ColumnType {
                table,
                column,
                expected,
                found,
            } => write!(
                f,
                "table {table:?} column {column:?} is {found}; the spec makes it {expected}"
            ),
            WriteError::SameDelimiter {
                first,
                second,
                byte,
            } => write!(
                f,
                "the {} and the {} are both {}; each delimiter needs its own byte",
                role_phrase(*first),
                role_phrase(*second),
                Quoted(&[*byte])
            ),
            WriteError::DelimiterNotAllowed { role, byte } => write!(
                f,
                "the {} {} is a letter, a digit or white space, which values hold",
                role_phrase(*role),
                Quoted(&[*byte])
            ),
            WriteError::NoRepetition { version } => write!(
                f,
                "the interchange version {} ({ISA_ID}{}) carries a repetition separator in {ISA_ID}{}, but \
                 the envelope field \"delimiters.repetition\" is not set; set it to the separator \
                 to write",
                Quoted(version),
                HeaderPositions::ISA.version,
                HeaderPositions::ISA.repetition
            ),
            WriteError::Unreadable(error) => {
                write!(f, "the written file could not be read back: {error}")
            }
            WriteError::Findings(findings) => write!(
                f,
                "the tables do not make a valid file ({}); nothing was written{}",
                Counted(findings.len(), "finding", "findings"),
                Numbered(findings)
            ),
            WriteError::EdgesColumnMissing { column } => write!(
                f,
                "table {EDGES_TABLE:?} has no column {:?}; its columns are {EdgeColumns}: add the \
                 column, or leave the edges table out",
                column.name()
            ),
            WriteError::Edge { row, fault } => write!(
                f,
                "the edges table is refused at the first fault, in row order, of the first check \
                 that fails (its cells, the rows it names, the reference columns): {}",
                AtRow(*row, fault)
            ),
        }
    }
}
