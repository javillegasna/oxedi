//! Values as element text, and segments as bytes.
//!
//! A segment is built from its parts, one per element or component, each
//! holding a value or nothing; an element that repeats has them for each repetition. A part with nothing and a part with empty text
//! both write an empty element; trailing empty elements, and trailing empty
//! components of a composite, are left out.

use std::io::Write as _;
use std::ops::Range;

use crate::column::Cell;
use crate::delimiters::Syntax;
use crate::segment::{SegmentOutput, SegmentSerializer, Trailing};
use crate::value::{
    ColumnType, ElementTextError, date_element, decimal_element, time_element, time_of_day,
};

/// An envelope date as `CCYYMMDD`, or as `YYMMDD` (the century dropped)
/// when the element holds six bytes at most; the reason when the date has
/// no four-digit year.
pub(super) fn envelope_date(days: i32, max: Option<usize>) -> Result<Vec<u8>, ElementTextError> {
    let full = date_element(days, None)?;
    match max {
        Some(max) if max < 8 => Ok(full.get(2..).unwrap_or_default().to_vec()),
        _ => Ok(full),
    }
}

/// An envelope time as `HHMM`, or `HHMMSS` when it has seconds and the
/// element holds them (an element of four bytes drops them); the reason
/// when the time falls outside one day.
pub(super) fn envelope_time(seconds: i32, max: Option<usize>) -> Result<Vec<u8>, ElementTextError> {
    if time_of_day(i64::from(seconds)).is_none() {
        return time_element(seconds, max);
    }
    let held = match max {
        Some(max) if max < 6 => seconds - seconds.rem_euclid(60),
        _ => seconds,
    };
    time_element(held, max)
}

/// Appends a cell's text for an element; `Ok(false)` for a null cell, the
/// reason when the value has no text the element can hold. `max` gives the
/// element's maximum length, which only dates and times read; `kind` gives
/// a decimal its scale.
pub(super) fn cell_text(
    cell: Cell<'_>,
    kind: ColumnType,
    max: impl FnOnce() -> Option<usize>,
    out: &mut Vec<u8>,
) -> Result<bool, ElementTextError> {
    let written = match cell {
        Cell::Null => return Ok(false),
        Cell::Binary(bytes) => {
            out.extend_from_slice(bytes);
            Ok(())
        }
        Cell::Int64(value) => {
            let _ = write!(out, "{value}");
            Ok(())
        }
        Cell::Decimal128(value) => kind
            .decimal_scale()
            .ok_or(ElementTextError::NoDecimalScale { kind })
            .map(|scale| decimal_element(value, scale, out)),
        Cell::Date32(days) => date_element(days, max()).map(|text| out.extend_from_slice(&text)),
        Cell::Time32(seconds) => {
            time_element(seconds, max()).map(|text| out.extend_from_slice(&text))
        }
        Cell::List(_) | Cell::Struct(_) => Err(ElementTextError::SeveralValues),
    };
    written.map(|()| true)
}

/// One element or component of a segment being built: its place, with the
/// repetition it belongs to (1 in an element that does not repeat), and the
/// range of its text in the builder's buffer, or nothing.
#[derive(Debug, Clone)]
pub(super) struct Part {
    pub(super) element: usize,
    pub(super) repetition: usize,
    pub(super) component: Option<usize>,
    pub(super) text: Option<Range<usize>>,
}

impl Part {
    /// The part's element, repetition and component; a simple one is component 1.
    #[inline]
    pub(super) fn place(&self) -> (usize, usize, usize) {
        (self.element, self.repetition, self.component.unwrap_or(1))
    }
}

/// Where the serializer stands among the elements, their repetitions and
/// their components, all 1-based, so that a part is reached with the calls its place needs.
struct Cursor {
    element: usize,
    repetition: usize,
    component: usize,
    /// The place of the last part seen, empty or not.
    seen: (usize, usize, usize),
}

impl Cursor {
    /// `true` for the first part at its place: of two parts for one place,
    /// the first is written and the second ignored.
    fn first_at_place(&mut self, part: &Part) -> bool {
        let place = part.place();
        let first = place > self.seen;
        if first {
            self.seen = place;
        }
        first
    }

    /// Starts every element up to the part's, then every repetition up to
    /// its own.
    #[inline]
    fn move_to_repetition<O: SegmentOutput>(
        &mut self,
        writer: &mut SegmentSerializer<'_, O>,
        part: &Part,
    ) -> Result<(), O::Error> {
        while self.element < part.element {
            writer.element()?;
            self.element += 1;
            self.repetition = 1;
            self.component = 1;
        }
        while self.repetition < part.repetition {
            writer.repetition()?;
            self.repetition += 1;
            self.component = 1;
        }
        Ok(())
    }

    /// Starts the part's element and repetition, then every component up to
    /// its own. An element holds either one simple part or components.
    fn move_to<O: SegmentOutput>(
        &mut self,
        writer: &mut SegmentSerializer<'_, O>,
        part: &Part,
    ) -> Result<(), O::Error> {
        self.move_to_repetition(writer, part)?;
        let component = part.component.unwrap_or(1);
        while self.component < component {
            writer.component();
            self.component += 1;
        }
        Ok(())
    }
}

/// Writes segment `id` from `parts` (sorted by place),
/// whose texts live in `texts`. A value holding a structural byte is escaped
/// with the syntax's release byte when it has one, and otherwise written as it
/// is: the caller reports it.
pub(super) fn write_segment(
    id: &[u8],
    parts: &[Part],
    texts: &[u8],
    syntax: Syntax,
    line_break: bool,
    out: &mut Vec<u8>,
) {
    let Ok(mut writer) = SegmentSerializer::begin(out, syntax, Trailing::Trim, id);
    let mut cursor = Cursor {
        element: 0,
        repetition: 1,
        component: 1,
        seen: (0, 0, 0),
    };
    for part in parts {
        if !cursor.first_at_place(part) {
            continue;
        }
        let text = part
            .text
            .as_ref()
            .and_then(|range| texts.get(range.clone()))
            .unwrap_or_default();
        if text.is_empty() {
            // An empty repetition after the first keeps its separator.
            if part.repetition > 1 {
                let Ok(()) = cursor.move_to_repetition(&mut writer, part);
            }
            continue;
        }
        let Ok(()) = cursor.move_to(&mut writer, part);
        let Ok(()) = writer.value(text);
    }
    let Ok(()) = writer.end();
    if line_break {
        out.push(b'\n');
    }
}
