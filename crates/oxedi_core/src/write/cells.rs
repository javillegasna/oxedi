//! The parts of the segment being written: a cell's text, checked for
//! delimiters and for a form its element can hold, a fixed text, and the
//! finished segment with where it came from.

use std::ops::Range;

use crate::column::{Cell, ColumnData, ListCell};
use crate::delimiters::{DelimiterRole, Syntax};

use super::emit::Emitter;
use super::finding::{Finding, ValueOrigin};
use super::plan::Spot;
use super::render::{Part, cell_text, write_segment};
use super::trace::Src;
use crate::message::ElementRef;
use crate::value::ElementTextError;

/// `true` when a value holding the delimiter `byte` is a finding under
/// `syntax`: the value is written as it is, or the byte is not one a release
/// byte escapes (the repetition separator).
fn reported(syntax: Syntax, byte: u8) -> bool {
    syntax.end.release.is_none() || !syntax.is_structural(byte)
}

/// `true` when `held` holds one of the `delimiters` that `syntax` reports.
#[inline(always)]
fn holds_reported(delimiters: &[(u8, DelimiterRole)], syntax: Syntax, held: &[u8]) -> bool {
    delimiters
        .iter()
        .any(|&(byte, _)| held.contains(&byte) && reported(syntax, byte))
}

/// Where a cell sits: indexes of its table and column, position of its row.
#[derive(Debug, Clone, Copy)]
pub(super) struct CellAt {
    table: usize,
    column: usize,
    row: usize,
}

impl CellAt {
    pub(super) fn new(table: usize, column: usize, row: usize) -> CellAt {
        CellAt { table, column, row }
    }
}

impl Emitter<'_> {
    /// Adds the text of one cell, checked, as an element or component; a
    /// list's items as the repetitions of its element.
    pub(super) fn push_cell(&mut self, segment: &[u8], place: Spot, at: CellAt) {
        let CellAt { table, column, row } = at;
        let src = Src::Cell { table, row, column };
        self.traces.entry(place.element, place.component, src);
        let all = self.data;
        let Some(data) = all.get(table).and_then(|data| data.column(column)) else {
            self.push_part(place, 1, None);
            return;
        };
        match data.get(row).unwrap_or(Cell::Null) {
            Cell::List(list) => self.push_list(segment, place, at, data, list),
            Cell::Null => self.push_part(place, 1, None),
            cell => self.push_value(segment, place, 1, at, (data, row, cell)),
        }
    }

    /// Adds each item of `list`, the cell of `data` at `at`, as a repetition
    /// of element `place`; none, reported, when several have no separator.
    #[inline(never)]
    fn push_list(
        &mut self,
        segment: &[u8],
        place: Spot,
        at: CellAt,
        data: &ColumnData,
        list: ListCell<'_>,
    ) {
        if list.len() > 1 && self.syntax.repetition.is_none() {
            let value = data.render(at.row).unwrap_or_default();
            let reason = ElementTextError::SeveralValues;
            self.report_unwritable(self.origin(at), segment, place, value, reason);
            return;
        }
        let composite =
            (self.spec.element_def(segment, place.element, None)).map(|def| &def.composite);
        for item in list.values() {
            let component = (item.field)
                .and_then(|field| composite?.keys().nth(field))
                .copied();
            let place = Spot { component, ..place };
            let (data, row) = item.held;
            let cell = data.get(row).unwrap_or(Cell::Null);
            self.push_value(segment, place, item.repetition, at, (data, row, cell));
        }
    }

    /// Adds the text of one value of the cell at `at`, checked.
    #[inline(always)]
    fn push_value(
        &mut self,
        segment: &[u8],
        place: Spot,
        repetition: usize,
        at: CellAt,
        (data, row, cell): (&ColumnData, usize, Cell<'_>),
    ) {
        let spec = self.spec;
        let max = || {
            spec.element_def(segment, place.element, place.component)
                .and_then(|def| def.length.max)
        };
        let start = self.texts.len();
        let written = (data.scalar().ok_or(ElementTextError::SeveralValues))
            .and_then(|kind| cell_text(cell, kind, max, &mut self.texts));
        let text = match written {
            Ok(written) => written.then_some(start..self.texts.len()),
            Err(reason) => {
                self.texts.truncate(start);
                let value = data.render(row).unwrap_or_default();
                self.report_unwritable(self.origin(at), segment, place, value, reason);
                None
            }
        };
        if let Some(range) = &text {
            let held = self.texts.get(range.clone()).unwrap_or_default();
            let syntax = self.syntax;
            if holds_reported(&self.delimiters, syntax, held) {
                let bytes = held.to_vec();
                let Spot { element, component } = place;
                self.check_delimiters(
                    syntax,
                    &self.origin(at),
                    segment,
                    element,
                    component,
                    &bytes,
                );
            }
        }
        self.push_part(place, repetition, text);
    }

    /// Where the values of the cell at `at` come from, as a finding names it.
    fn origin(&self, at: CellAt) -> ValueOrigin {
        ValueOrigin::Cell {
            table: self.tables.name(at.table),
            row: at.row,
            column: self.tables.column_name(at.table, at.column),
        }
    }

    #[inline]
    fn push_part(&mut self, place: Spot, repetition: usize, text: Option<Range<usize>>) {
        self.parts.push(Part {
            element: place.element,
            repetition,
            component: place.component,
            text,
        });
    }

    pub(super) fn push_text(&mut self, element: usize, component: Option<usize>, bytes: &[u8]) {
        let start = self.texts.len();
        self.texts.extend_from_slice(bytes);
        let place = Spot { element, component };
        self.push_part(place, 1, Some(start..self.texts.len()));
    }

    /// Reports a cell with no text its element can hold.
    #[cold]
    fn report_unwritable(
        &mut self,
        origin: ValueOrigin,
        segment: &[u8],
        Spot { element, component }: Spot,
        value: String,
        reason: ElementTextError,
    ) {
        self.findings.push(Finding::NotWritable {
            origin,
            place: ElementRef::new(segment.to_vec(), element, component),
            value,
            reason,
        });
    }

    /// Reports a value that holds a delimiter that `syntax` does not escape.
    #[cold]
    pub(super) fn check_delimiters(
        &mut self,
        syntax: Syntax,
        origin: &ValueOrigin,
        segment: &[u8],
        element: usize,
        component: Option<usize>,
        bytes: &[u8],
    ) {
        for &(delimiter, role) in &self.delimiters {
            if bytes.contains(&delimiter) && reported(syntax, delimiter) {
                self.findings.push(Finding::DelimiterInValue {
                    origin: origin.clone(),
                    place: ElementRef::new(segment.to_vec(), element, component),
                    value: bytes.to_vec(),
                    delimiter,
                    role,
                });
            }
        }
    }

    /// Writes the segment built in `parts` with the table syntax, recording
    /// the row it comes from.
    pub(super) fn finish_segment(&mut self, id: &[u8], row: Option<(usize, usize)>) {
        self.finish_segment_with(self.syntax, id, row);
    }

    /// [`Emitter::finish_segment`] with the `syntax` the segment's values were checked with.
    pub(super) fn finish_segment_with(
        &mut self,
        syntax: Syntax,
        id: &[u8],
        row: Option<(usize, usize)>,
    ) {
        write_segment(
            id,
            &self.parts,
            &self.texts,
            syntax,
            self.envelope.line_break,
            &mut self.out,
        );
        self.traces.close(row);
    }
}
