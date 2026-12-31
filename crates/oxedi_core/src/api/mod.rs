//! The door a binding uses: the reads and lookups with their options and
//! defaults as typed values, and the types they take and give. A binding
//! imports from here only; the stage modules are for the core's tests,
//! benches and Rust tools.
//!
//! The folder holds: `choice.rs` (which spec, delimiters and segments a read
//! uses), `classification.rs` (what a mask does with each column of a spec),
//! `default_table.rs` (the table a read gives when none is named),
//! `read.rs` (the reads over a whole file), `batches.rs` (a stream cut into
//! batches), `file.rs` (the `file` table), `segments.rs` (the `segments` table),
//! `elements.rs` (the `elements` table), `every.rs` (the `*` table),
//! `source.rs` (each of those tables and a spec's, read alone through one type),
//! `identity.rs` (the built-in a
//! transaction set, a version and a guide name), `mask.rs` (masking an external
//! validator's diagnostics), `transaction.rs` (refusing a file of another
//! transaction set than the spec reads) and `tests/`.

mod batches;
mod choice;
mod classification;
mod default_table;
mod elements;
mod every;
mod file;
mod identity;
mod mask;
mod read;
mod segments;
mod source;
mod transaction;

// This door's own reads, choices and batches.
pub use crate::project::MaskedAs;
pub use batches::{Batch, BatchBy, Batches};
pub use choice::{ChosenSpec, DelimiterChoice, SegmentChoice, SpecChoice};
pub use classification::{
    CLASSIFICATION_TABLE, ColumnClass, ColumnState, Decider, classification, classification_table,
};
pub use default_table::default_table;
pub use elements::{ELEMENTS_TABLE, elements_columns, elements_table};
pub use every::{EVERY_TABLE, TABLES_COLUMN, every_tables, every_type};
pub use file::{FILE_TABLE, file_columns, file_table};
pub use identity::{Identity, builtin};
pub use mask::mask_diagnostics;
pub use read::{ReadOptions, Reading, read, read_tables, read_with};
pub use segments::{RAW_COLUMN, SEGMENTS_TABLE, segments_columns, segments_table};
pub use source::TableSource;
pub use transaction::check_transaction;

// The errors of the checked values a binding passes in.
pub use crate::delimiters::{DelimiterLength, DelimiterRole};
pub use crate::document::{SegmentIndex, SegmentOutOfRange};
pub use crate::value::FloatForDecimal;
pub use crate::write::{EnvelopeValueError, GroupCode};

// Specs: loading, composing, validating and the conformance kits.
pub use crate::conformance::{
    CaseFault, CaseReport, Difference, KitReport, Line, Outcome, run_kit,
};
pub use crate::spec::{
    AutomaticTablesError, BatchesError, ClassifiedBy, ColumnSource, NamedTablesError,
    OtherTransaction, ROW_COLUMN, Repeat, ReservedTable, Spec, TableDef, TableKind, TableSet,
    TableSourceError, UnknownColumn, UnknownTable, WholeRead, require_column, spec_schema,
    table_columns, table_schema,
};
pub use crate::spec_load::{
    Builtin, Change, ChangeKind, Kit, KitOutput, LoadedSpec, SpecError, UnknownBuiltin,
    UnknownGuide, UnknownVersion, Version,
};
pub use crate::validate::{Capability, Invalid, Reasons, Valid, Validation, validate};

// Reading: the document, its segments and the diagnostics.
pub use crate::delimiters::Delimiters;
pub use crate::diagnostic::{Diagnostic, LoopPath, LoopRef, Rule, SnipLevel};
pub use crate::document::{Document, DocumentError};
pub use crate::element::Element;
pub use crate::engine::loop_paths;
pub use crate::mask::{ColumnListError, Mask, MaskError, Unlistable};
pub use crate::process::{ReadingError, TableReadError};
pub use crate::segment::Segment;
pub use crate::trivia::LeadingTrivia;
pub use crate::vocabulary::DateMode;

// Tables: the columns and the checked conversions into their cells.
pub use crate::column::{
    Cell, CellError, Column, ColumnData, ListCell, NestedType, RowError, StructCell, Table, Tables,
};
pub use crate::value::{
    ColumnType, TimeUnit, date_from_midnight, date_from_millis, decimal_display, integer_from_f64,
    integer_from_i128, integer_from_u128, rescale, seconds_from,
};

// Writing: the envelope and the findings.
pub use crate::write::{Envelope, Finding, WriteError, write, write_with_findings};

// What a problem says: its shape.
pub use crate::problem::{Detail, Place, Problem};

#[cfg(test)]
mod tests;
