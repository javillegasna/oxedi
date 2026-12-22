//! One pass over a segment stream with every consumer of the engine's events.
//!
//! The processor feeds each segment to the loop engine and hands the events
//! it returns to the structure checker and to the projector, so the loop
//! structure, the structural and element diagnostics and the table rows all
//! come from the same walk. [`Processor::run`] does the same over a whole
//! document and is the same code path. Given `Some(mask)`, [`Processor::run`]
//! and [`Processor::with_mask`] mask the columns the spec flags as patient
//! data and the datums of every diagnostic, the checker's included, read from
//! a place such a column reads (see [`Projector::with_mask`]); `None` masks
//! nothing. [`Processor::with_set`] and [`Processor::run_with`] fill the
//! tables of a [`TableSet`], the automatic ones included for
//! [`TableSet::All`].
//!
//! It also holds [`ReadingError`], why a read of a whole file cannot be made,
//! and [`TableReadError`], why the rows of one table cannot be built.

use crate::check::StructureChecker;
use crate::column::{RowError, Tables};
use crate::delimiters::Delimiters;
use crate::diagnostic::Diagnostic;
use crate::document::{Document, DocumentError};
use crate::engine::{Event, LoopEngine};
use crate::mask::Mask;
use crate::project::Projector;
use crate::segment::Segment;
use crate::spec::{AutomaticTablesError, Derivation, NamedTablesError, Spec, TableSet};

/// What one segment, or the end of the stream, produced.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Output {
    events: Vec<Event>,
    diagnostics: Vec<Diagnostic>,
}

impl Output {
    /// The engine's events, in order.
    pub fn events(&self) -> &[Event] {
        &self.events
    }

    /// The structure checker's diagnostics, then the projector's.
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }
}

/// Why a read of a whole file cannot be made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadingError {
    /// The bytes cannot be indexed as a document.
    Document(DocumentError),
    /// The read asks for every table, and the spec cannot derive its
    /// automatic tables.
    Automatic(AutomaticTablesError),
}

impl std::error::Error for ReadingError {}

/// Why the rows of one table read alone cannot be built.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TableReadError {
    /// The spec has no table of the name, or cannot derive the automatic
    /// tables the name is looked up among.
    Named(NamedTablesError),
    /// A row does not fit the table's columns.
    Row(RowError),
}

impl std::error::Error for TableReadError {}

impl From<NamedTablesError> for TableReadError {
    fn from(error: NamedTablesError) -> Self {
        TableReadError::Named(error)
    }
}

impl From<RowError> for TableReadError {
    fn from(error: RowError) -> Self {
        TableReadError::Row(error)
    }
}

/// The loop engine, the structure checker and the projector, fed together.
#[derive(Debug, Clone)]
pub struct Processor<'s> {
    engine: LoopEngine<'s>,
    checker: StructureChecker<'s>,
    projector: Projector<'s>,
    output: Output,
}

impl<'s> Processor<'s> {
    /// A processor at the root with empty tables; `delimiters` are those the
    /// segments were read with.
    pub fn new(spec: &'s Spec, delimiters: &Delimiters) -> Self {
        Self {
            engine: LoopEngine::new(spec),
            checker: StructureChecker::new(spec, delimiters),
            projector: Projector::new(spec, delimiters),
            output: Output::default(),
        }
    }

    /// A processor whose projector fills the tables of `set`; see
    /// [`Projector::with_set`]. The events and the diagnostics are those of
    /// [`Processor::new`]. Why the automatic tables of [`TableSet::All`]
    /// cannot be derived is an [`AutomaticTablesError`].
    pub fn with_set(
        spec: &'s Spec,
        delimiters: &Delimiters,
        set: TableSet,
        derivation: Derivation,
    ) -> Result<Self, AutomaticTablesError> {
        Ok(Self {
            engine: LoopEngine::new(spec),
            checker: StructureChecker::new(spec, delimiters),
            projector: Projector::with_set(spec, delimiters, set, derivation)?,
            output: Output::default(),
        })
    }

    /// A processor whose projector fills only the tables named in `names`;
    /// see [`Projector::with_tables`]. The events and the diagnostics are
    /// those of [`Processor::new`], except a text value too large to store
    /// in a table left out, which is not reported. A name no table has, or an
    /// automatic table the spec cannot derive, is a [`NamedTablesError`].
    pub fn with_tables(
        spec: &'s Spec,
        delimiters: &Delimiters,
        names: &[&str],
        derivation: Derivation,
    ) -> Result<Self, NamedTablesError> {
        Ok(Self {
            engine: LoopEngine::new(spec),
            checker: StructureChecker::new(spec, delimiters),
            projector: Projector::with_tables(spec, delimiters, names, derivation)?,
            output: Output::default(),
        })
    }

    /// The same processor; with `Some(mask)`, masking the columns the spec
    /// flags as patient data and the datums read from them (see
    /// [`Projector::with_mask`]). With `None` it is returned unchanged.
    pub fn with_mask(mut self, mask: Option<&'s Mask>) -> Self {
        if let Some(mask) = mask {
            self.projector = self.projector.with_mask(mask);
        }
        self
    }

    /// The columns the mask shows on purpose; see [`Projector::shown`].
    pub fn shown(&self) -> &[String] {
        self.projector.shown()
    }

    /// Consumes one segment. The output is valid until the next call.
    pub fn feed(&mut self, segment: &Segment<'_>) -> &Output {
        self.output.events.clear();
        self.output.diagnostics.clear();
        self.output
            .events
            .extend_from_slice(self.engine.feed(segment));
        // The events carry the occurrence each captured segment matched, so
        // the two consumers are independent; the checker's diagnostics come
        // first.
        let events = &self.output.events;
        self.projector.on(segment, events, self.engine.path());
        self.output.diagnostics.extend_from_slice(self.checker.on(
            segment,
            events,
            self.engine.path(),
        ));
        self.projector
            .mask_datums(&mut self.output.diagnostics, Some(segment));
        self.output
            .diagnostics
            .extend_from_slice(self.projector.diagnostics());
        &self.output
    }

    /// Closes every loop still open and appends the rows they were
    /// collecting. The processor is then back at the root, as a new one;
    /// take the tables before feeding it another stream.
    pub fn finish(&mut self) -> &Output {
        self.output.events.clear();
        self.output.diagnostics.clear();
        let events = self.engine.finish();
        self.output.events.extend_from_slice(events);
        self.output
            .diagnostics
            .extend_from_slice(self.checker.finish(events));
        self.projector
            .mask_datums(&mut self.output.diagnostics, None);
        self.output
            .diagnostics
            .extend_from_slice(self.projector.finish(events));
        &self.output
    }

    /// The diagnostics of the latest `feed` or `finish`.
    pub fn diagnostics(&self) -> &[Diagnostic] {
        self.output.diagnostics()
    }

    /// Moves every appended row out; see [`Projector::take_tables`]. A text
    /// column holds at most `i32::MAX` bytes until drained (a value past that
    /// is reported and its cell is null), so drain per transaction. Each
    /// stream's tables stand on their own: take them before feeding another
    /// stream, because `finish` restarts row numbers.
    pub fn take_tables(&mut self) -> Tables {
        self.projector.take_tables()
    }

    /// Processes a whole document: every segment, then `finish`. Returns
    /// the tables and every diagnostic in stream order. With `Some(mask)`,
    /// the columns the spec flags as patient data and the datums read from
    /// them are masked.
    pub fn run(
        spec: &Spec,
        document: &Document<'_>,
        mask: Option<&Mask>,
    ) -> (Tables, Vec<Diagnostic>) {
        Processor::new(spec, document.delimiters())
            .with_mask(mask)
            .run_document(document)
    }

    /// Processes a whole document as [`Processor::run`] does, filling the
    /// tables of `set`. Why the automatic tables of [`TableSet::All`] cannot
    /// be derived is an [`AutomaticTablesError`].
    pub fn run_with(
        spec: &Spec,
        document: &Document<'_>,
        mask: Option<&Mask>,
        set: TableSet,
        derivation: Derivation,
    ) -> Result<(Tables, Vec<Diagnostic>), AutomaticTablesError> {
        let run = Processor::run_with_shown(spec, document, mask, set, derivation)?;
        Ok((run.0, run.1))
    }

    /// [`Processor::run_with`], with the columns the mask shows on purpose
    /// (see [`Processor::shown`]).
    pub(crate) fn run_with_shown(
        spec: &Spec,
        document: &Document<'_>,
        mask: Option<&Mask>,
        set: TableSet,
        derivation: Derivation,
    ) -> Result<(Tables, Vec<Diagnostic>, Vec<String>), AutomaticTablesError> {
        let processor = Processor::with_set(spec, document.delimiters(), set, derivation)?;
        let processor = processor.with_mask(mask);
        let shown = processor.shown().to_vec();
        let (tables, diagnostics) = processor.run_document(document);
        Ok((tables, diagnostics, shown))
    }

    /// Processes a whole document as [`Processor::run`] does, filling only
    /// the tables named in `names` and collecting no diagnostics. Each table
    /// it returns holds the rows `run` gives that table with the `mask`
    /// given to `run`. A name no table has, or an automatic table the spec
    /// cannot derive, is a [`NamedTablesError`].
    pub fn run_tables(
        spec: &Spec,
        document: &Document<'_>,
        names: &[&str],
        mask: Option<&Mask>,
        derivation: Derivation,
    ) -> Result<Tables, NamedTablesError> {
        let run = Processor::run_tables_shown(spec, document, names, mask, derivation);
        run.map(|(tables, _)| tables)
    }

    /// [`Processor::run_tables`], with the columns of those tables the mask
    /// shows on purpose (see [`Processor::shown`]).
    pub(crate) fn run_tables_shown(
        spec: &Spec,
        document: &Document<'_>,
        names: &[&str],
        mask: Option<&Mask>,
        derivation: Derivation,
    ) -> Result<(Tables, Vec<String>), NamedTablesError> {
        let processor = Processor::with_tables(spec, document.delimiters(), names, derivation)?;
        let processor = processor.with_mask(mask);
        let shown = processor.shown().to_vec();
        Ok((processor.run_document_tables(document), shown))
    }

    /// Feeds every segment of `document`, then finishes, collecting the
    /// diagnostics.
    pub(crate) fn run_document(mut self, document: &Document<'_>) -> (Tables, Vec<Diagnostic>) {
        let mut diagnostics = Vec::new();
        // One segment buffer for the whole pass: each segment is parsed into
        // the previous one's element and composite vectors.
        let mut segment = Segment::empty();
        let mut index = 0;
        while document.segment_into(index, &mut segment) {
            diagnostics.extend_from_slice(self.feed(&segment).diagnostics());
            index += 1;
        }
        diagnostics.extend_from_slice(self.finish().diagnostics());
        (self.take_tables(), diagnostics)
    }

    /// Feeds every segment of `document`, then finishes, keeping only the
    /// tables.
    pub(crate) fn run_document_tables(mut self, document: &Document<'_>) -> Tables {
        let mut segment = Segment::empty();
        let mut index = 0;
        while document.segment_into(index, &mut segment) {
            self.feed(&segment);
            index += 1;
        }
        self.finish();
        self.take_tables()
    }
}

#[cfg(test)]
mod tests;
