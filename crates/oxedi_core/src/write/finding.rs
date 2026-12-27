//! What keeps tables from becoming a valid file: the findings about their
//! data, where each value came from, and the errors that stop a write.

use crate::column::NestedType;
use crate::delimiters::DelimiterRole;
use crate::diagnostic::Diagnostic;
use crate::document::DocumentError;
use crate::message::ElementRef;
use crate::spec::{EdgeColumn, UnknownColumn, UnknownTable};
use crate::value::ElementTextError;

use super::envelope::Field as EnvelopeSource;
use super::refusal::PlanError;

/// Where a written value comes from. Rows are 0-based positions in the
/// table as given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValueOrigin {
    /// One cell of a table.
    Cell {
        /// The table.
        table: String,
        /// The row's position.
        row: usize,
        /// The column.
        column: String,
    },
    /// A row of a table, when no single column is at fault.
    Row {
        /// The table.
        table: String,
        /// The row's position.
        row: usize,
    },
    /// A field of the envelope.
    Envelope {
        /// The field, which `name()` writes, e.g. `sender_id`.
        field: EnvelopeSource,
    },
}

/// One reason the tables do not make a valid file. Rows are 0-based
/// positions in the table as given; a reference or a row number is a value
/// of a `row` column, which reading fills with the 1-based ordinal of the
/// row's loop instance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Finding {
    /// A value holds one of the interchange's delimiters, so written as it
    /// is it would split its element, segment or repeat.
    DelimiterInValue {
        /// Where the value comes from.
        origin: ValueOrigin,
        /// The element or component it fills, e.g. `NM103` or `SVC01-2`.
        place: ElementRef,
        /// The value.
        value: Vec<u8>,
        /// The delimiter byte it holds.
        delimiter: u8,
        /// What the delimiter does in the file.
        role: DelimiterRole,
    },
    /// The automatic table of an envelope loop is not given or is empty, so
    /// nothing says how many instances of the loop the file has.
    NoEnvelopeRow {
        /// The table, named like its loop.
        table: String,
    },
    /// A row's reference to the table above it is null or names no row of
    /// that table, so the row has no place in the file.
    MissingParent {
        /// The table.
        table: String,
        /// The row.
        row: usize,
        /// The reference column.
        column: String,
        /// The reference, the `row` of the parent row it names (1-based as
        /// read); `None` when null.
        value: Option<i64>,
        /// The table the reference points into.
        parent: String,
    },
    /// A row's reference to a table further up contradicts the row it
    /// belongs to: that row refers to another one.
    MismatchedReference {
        /// The table.
        table: String,
        /// The row.
        row: usize,
        /// The contradicting reference column.
        column: String,
        /// Its value.
        value: i64,
        /// The column that places the row.
        through: String,
        /// The table the row belongs to a row of.
        parent: String,
        /// That row.
        parent_row: usize,
        /// That row's reference in `column`.
        expected: i64,
    },
    /// Two rows of a table carry the same row number, so a reference to it
    /// cannot tell them apart.
    DuplicateRowNumber {
        /// The table.
        table: String,
        /// The second row.
        row: usize,
        /// The row number both carry, a `row` value (1-based as read).
        value: i64,
        /// The first row that carries it.
        first: usize,
    },
    /// A row's place in the file comes before a row its table lists ahead
    /// of it: the rows of one parent are not together, or not in their
    /// parents' order.
    OutOfOrder {
        /// The table.
        table: String,
        /// The row written late.
        row: usize,
        /// The reference column that places it.
        column: String,
        /// Its reference.
        value: i64,
        /// The row of the same table already written.
        previous: usize,
    },
    /// A value has no text its element can hold.
    NotWritable {
        /// Where the value comes from.
        origin: ValueOrigin,
        /// The element or component it fills.
        place: ElementRef,
        /// The value as text.
        value: String,
        /// Why, e.g. `a date needs a year from 1 to 9999`.
        reason: ElementTextError,
    },
    /// A diagnostic from reading the written file back, with where the
    /// value at fault came from when the writer knows it.
    ReadBack {
        /// Where the value or row at fault comes from.
        origin: Option<ValueOrigin>,
        /// The diagnostic about the written file.
        diagnostic: Box<Diagnostic>,
    },
}

/// Why tables could not be written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WriteError {
    /// The spec's tables cannot make a valid file.
    Plan(PlanError),
    /// A table the spec does not define.
    UnknownTable(UnknownTable),
    /// Declared and automatic tables given together: they hold the same
    /// values, so a write reads one set or the other.
    MixedTables {
        /// The first declared table given.
        declared: String,
        /// The first automatic table given.
        automatic: String,
    },
    /// The automatic table of the outermost envelope loop has several rows,
    /// and a write makes one interchange.
    SeveralInterchanges {
        /// The table.
        table: String,
        /// How many rows it has.
        rows: usize,
    },
    /// A column the spec's table does not have.
    UnknownColumn(UnknownColumn),
    /// A column whose type is not the one the spec gives it.
    ColumnType {
        /// The table.
        table: String,
        /// The column.
        column: String,
        /// The spec's type.
        expected: NestedType,
        /// The column's type.
        found: NestedType,
    },
    /// Two delimiters are the same byte.
    SameDelimiter {
        /// The first delimiter's role.
        first: DelimiterRole,
        /// The second delimiter's role.
        second: DelimiterRole,
        /// The byte both use.
        byte: u8,
    },
    /// A delimiter is a letter, a digit or white space, which values hold.
    DelimiterNotAllowed {
        /// The delimiter's role.
        role: DelimiterRole,
        /// The byte.
        byte: u8,
    },
    /// The interchange header carries a repetition separator, and the
    /// envelope's delimiters have none.
    NoRepetition {
        /// The interchange version (ISA12) the header writes.
        version: Vec<u8>,
    },
    /// The written file could not be read back.
    Unreadable(DocumentError),
    /// The tables do not make a valid file; nothing was written.
    Findings(Vec<Finding>),
    /// The `edges` table given with the tables lacks one of its columns.
    EdgesColumnMissing {
        /// The first column of [`EdgeColumn::ALL`] it lacks.
        column: EdgeColumn,
    },
    /// A row of the `edges` table given with the tables cannot be used. The
    /// checks run in order (each edge's cells, the rows the edges name, the
    /// reference columns the edges reach), and the first that fails reports
    /// its first faulty row, in row order.
    Edge {
        /// The row's 0-based position in the given `edges` table.
        row: usize,
        /// What is wrong with it.
        fault: EdgeFault,
    },
}

/// What is wrong with a row of a given `edges` table.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum EdgeFault {
    /// A cell is null.
    Null {
        /// The column.
        column: EdgeColumn,
    },
    /// An ordinal below 1.
    NotAnOrdinal {
        /// The column.
        column: EdgeColumn,
        /// The ordinal given.
        value: i64,
    },
    /// A loop name the spec does not define.
    UnknownLoop {
        /// The column.
        column: EdgeColumn,
        /// The name given.
        name: Vec<u8>,
    },
    /// A kind no [`crate::spec::EdgeKind`] spells.
    UnknownKind {
        /// The kind given.
        value: Vec<u8>,
    },
    /// The spec does not put the child's loop inside the parent's.
    NotAParent {
        /// The child's loop name.
        child: String,
        /// The parent's loop name.
        parent: String,
        /// The loops the spec puts the child's loop in, in spec order; empty
        /// for a top-level loop.
        parents: Vec<String>,
    },
    /// An instance already given a parent by an earlier row.
    DuplicateChild {
        /// The instance's loop name.
        loop_name: String,
        /// The instance's 1-based ordinal.
        ordinal: i64,
        /// The 0-based position of the earlier row.
        first: usize,
    },
    /// An instance the table of its loop has no row of: the parent of an
    /// edge whose child row is given.
    NoSuchRow {
        /// The instance's loop name.
        loop_name: String,
        /// The instance's 1-based ordinal.
        ordinal: i64,
        /// The table that holds the instances of that loop.
        table: String,
    },
    /// The edges put a row's instance under another instance than its
    /// reference column names: the fault of the row's own edge.
    Contradicts {
        /// The table of the row.
        table: String,
        /// The row's 0-based position in that table.
        table_row: usize,
        /// The reference column, named after the ancestor table it refers to.
        column: String,
        /// The 1-based ordinal the column holds.
        value: i64,
        /// The 1-based ordinal of the instance the edges reach.
        edges: i64,
    },
    /// The edges lead a row's instance to a table farther out without passing
    /// one its reference column names: the fault of the row's own edge.
    PassedBy {
        /// The table of the row.
        table: String,
        /// The row's 0-based position in that table.
        table_row: usize,
        /// The reference column, named after the ancestor table it refers to.
        column: String,
        /// The 1-based ordinal the column holds.
        value: i64,
    },
}

impl WriteError {
    /// The findings that refused the tables; empty unless the error is
    /// [`WriteError::Findings`].
    pub fn findings(&self) -> &[Finding] {
        match self {
            WriteError::Findings(findings) => findings,
            _ => &[],
        }
    }
}

impl std::error::Error for WriteError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        // `Plan` and `Unreadable` print their inner error in full, so the
        // chain stops here instead of printing it a second time.
        match self {
            WriteError::Plan(_)
            | WriteError::UnknownTable(_)
            | WriteError::MixedTables { .. }
            | WriteError::SeveralInterchanges { .. }
            | WriteError::UnknownColumn(_)
            | WriteError::ColumnType { .. }
            | WriteError::SameDelimiter { .. }
            | WriteError::DelimiterNotAllowed { .. }
            | WriteError::NoRepetition { .. }
            | WriteError::Unreadable(_)
            | WriteError::Findings(_)
            | WriteError::EdgesColumnMissing { .. }
            | WriteError::Edge { .. } => None,
        }
    }
}

impl From<UnknownTable> for WriteError {
    fn from(error: UnknownTable) -> Self {
        WriteError::UnknownTable(error)
    }
}

impl From<UnknownColumn> for WriteError {
    fn from(error: UnknownColumn) -> Self {
        WriteError::UnknownColumn(error)
    }
}

impl From<PlanError> for WriteError {
    fn from(error: PlanError) -> Self {
        WriteError::Plan(error)
    }
}
