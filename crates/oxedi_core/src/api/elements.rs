//! The `elements` table: one row per piece of each segment's text, as the
//! segment parser splits it, with where the piece sits in the file.

use std::ops::Range;

use super::choice::SegmentChoice;
use super::file::{count, owned};
use crate::column::{Cell, RowError, Table};
use crate::delimiters::Delimiters;
use crate::document::Document;
use crate::element::{Pieces, Value, unescape};
use crate::mask::Mask;
use crate::spec::{ElementDef, ReservedTable, SegmentDef, Spec};
use crate::value::ColumnType;

/// The name of the table.
pub const ELEMENTS_TABLE: &str = ReservedTable::Elements.name();

/// The table's columns, in order. Text is the bytes of a kind's word, of a
/// value or of a name.
const COLUMNS: [(&str, ColumnType); 8] = [
    ("segment", ColumnType::Int64 { scale: 0 }),
    ("kind", ColumnType::Binary),
    ("element", ColumnType::Int64 { scale: 0 }),
    ("component", ColumnType::Int64 { scale: 0 }),
    ("start", ColumnType::Int64 { scale: 0 }),
    ("end", ColumnType::Int64 { scale: 0 }),
    ("value", ColumnType::Binary),
    ("name", ColumnType::Binary),
];

/// The columns a masked read leaves out: a value, and the byte range that
/// gives its length.
const HIDDEN: [&str; 3] = ["start", "end", "value"];

/// The columns of the `elements` table: name and type. A read with a `mask`
/// has no `start`, `end` or `value` column.
pub fn elements_columns(mask: Option<&Mask>) -> Vec<(String, ColumnType)> {
    let shown = |name: &str| mask.is_none() || !HIDDEN.contains(&name);
    owned(COLUMNS.iter().filter(|(name, _)| shown(name)))
}

/// What a piece of a segment's text is.
#[derive(Debug, Clone, Copy)]
enum Kind {
    /// The segment identifier.
    Id,
    /// An element that holds one value.
    Simple,
    /// An element that holds components; it has no value of its own.
    Composite,
    /// One value of a composite element.
    Component,
}

impl Kind {
    /// The word the `kind` column holds.
    const fn word(self) -> &'static str {
        match self {
            Kind::Id => "id",
            Kind::Simple => "simple",
            Kind::Composite => "composite",
            Kind::Component => "component",
        }
    }
}

/// One row: a piece, where it sits and what the spec calls it.
struct Piece<'a> {
    kind: Kind,
    /// 1-based element position; `None` for the identifier.
    element: Option<usize>,
    /// 1-based component position; `Some` for a component only.
    component: Option<usize>,
    /// The piece's bytes in the file, 0-based, the end one past the last.
    range: Range<usize>,
    /// The bytes as written, without the delimiters around them.
    written: &'a [u8],
    /// The name the spec gives the place, when it defines it.
    name: Option<&'a str>,
}

/// The table being filled and what every row of the current segment shares.
struct Rows<'a> {
    table: Table,
    masked: bool,
    /// 0-based index of the segment whose pieces are being appended.
    segment: usize,
    release: Option<u8>,
    /// The spec's definition of the current segment's elements, if any.
    def: Option<&'a SegmentDef>,
}

/// The `elements` table of `document`: for each segment `segments` chooses
/// that has text, in document order, a row for its identifier (`id`) and one per element
/// (`simple`, or `composite` followed by one `component` row per value), as
/// the segment parser splits them. `segment` is the 0-based index the
/// `segments` table and the diagnostics use; `element` and `component` are
/// 1-based, NULL where the kind has none. `start` and `end` (one past the
/// last byte) are 0-based offsets in the file of the piece as written,
/// release bytes included and delimiters left out. `value` is the piece
/// without its release bytes, empty for an empty piece and NULL for a
/// composite. `name` is the name `spec` gives the element or component, NULL
/// when it defines none and for the identifier. A `mask` leaves out the
/// `start`, `end` and `value` columns. Only the chosen segments are read.
pub fn elements_table(
    spec: &Spec,
    document: &Document<'_>,
    segments: SegmentChoice,
    mask: Option<&Mask>,
) -> Result<Table, RowError> {
    let delims = document.delimiters();
    let mut rows = Rows {
        table: Table::new(ELEMENTS_TABLE, elements_columns(mask)),
        masked: mask.is_some(),
        segment: 0,
        release: delims.release,
        def: None,
    };
    for at in segments.indexes(document.len()) {
        let Some(span) = document.span(at) else {
            break;
        };
        let body = document.as_bytes().get(span.body.clone());
        // A piece with no text (a line break alone, `~~`) has no id and no
        // elements, so it gives no rows.
        let Some(body) = body.filter(|body| !body.is_empty()) else {
            continue;
        };
        rows.segment = at;
        rows.segment_rows(spec, body, span.body.start, delims)?;
    }
    Ok(rows.table)
}

/// The pieces `text` splits into on `separator`, each with its range in the
/// file: the first starts at `start` and one separator byte sits between two
/// pieces.
fn placed(
    text: &[u8],
    separator: u8,
    release: Option<u8>,
    start: usize,
) -> impl Iterator<Item = (Range<usize>, &[u8])> {
    Pieces::new(text, separator, release).scan(start, |next, piece| {
        let range = *next..*next + piece.len();
        *next = range.end + 1;
        Some((range, piece))
    })
}

impl<'a> Rows<'a> {
    /// Appends the rows of the segment whose text `body` starts at
    /// `body_start` in the file: its identifier, then its elements.
    fn segment_rows(
        &mut self,
        spec: &'a Spec,
        body: &[u8],
        body_start: usize,
        delims: &Delimiters,
    ) -> Result<(), RowError> {
        let pieces = placed(body, delims.element, self.release, body_start);
        for (position, (range, written)) in pieces.enumerate() {
            if position == 0 {
                self.def = spec.segment(written);
                self.push(&Piece {
                    kind: Kind::Id,
                    element: None,
                    component: None,
                    range,
                    written,
                    name: None,
                })?;
            } else {
                self.element_rows(position, range, written, delims.component)?;
            }
        }
        Ok(())
    }

    /// Appends the rows of the element at 1-based `position`: one `simple`
    /// row when its text holds no unescaped component separator, as the
    /// segment parser decides, else a `composite` row and its components.
    fn element_rows(
        &mut self,
        position: usize,
        range: Range<usize>,
        written: &[u8],
        separator: u8,
    ) -> Result<(), RowError> {
        let def = self.def.and_then(|def| def.elements.get(&position));
        let mut whole = Piece {
            kind: Kind::Simple,
            element: Some(position),
            component: None,
            range: range.clone(),
            written,
            name: def.map(|def| def.name.as_str()),
        };
        let mut parts = Pieces::new(written, separator, self.release);
        parts.next();
        if parts.is_done() {
            return self.push(&whole);
        }
        whole.kind = Kind::Composite;
        self.push(&whole)?;
        let components = placed(written, separator, self.release, range.start);
        for (at, (range, written)) in components.enumerate() {
            let component = at + 1;
            self.push(&Piece {
                kind: Kind::Component,
                element: Some(position),
                component: Some(component),
                range,
                written,
                name: def.and_then(|def| component_name(def, component)),
            })?;
        }
        Ok(())
    }

    /// Appends one row; a masked table takes no range and no value.
    fn push(&mut self, piece: &Piece<'_>) -> Result<(), RowError> {
        let [segment, element, component, start, end] = integers([
            ("segment", Some(self.segment)),
            ("element", piece.element),
            ("component", piece.component),
            ("start", Some(piece.range.start)),
            ("end", Some(piece.range.end)),
        ])?;
        let kind = Cell::Binary(piece.kind.word().as_bytes());
        let name = piece
            .name
            .map(str::as_bytes)
            .map_or(Cell::Null, Cell::Binary);
        if self.masked {
            return self
                .table
                .push_row(&[segment, kind, element, component, name]);
        }
        let value = piece.value(self.release);
        let value = value.as_deref().map_or(Cell::Null, Cell::Binary);
        self.table
            .push_row(&[segment, kind, element, component, start, end, value, name])
    }
}

impl<'a> Piece<'a> {
    /// The piece's value: the identifier as written, as the segment parser
    /// keeps it, an element's or a component's text without its release
    /// bytes, and none for a composite, which has parts instead.
    fn value(&self, release: Option<u8>) -> Option<Value<'a>> {
        match self.kind {
            Kind::Id => Some(Value::Borrowed(self.written)),
            Kind::Simple | Kind::Component => Some(unescape(self.written, release)),
            Kind::Composite => None,
        }
    }
}

/// One integer cell per `(column, value)`, in order; a value that is not
/// there is NULL, and one past `i64` is refused with its column.
fn integers<const N: usize>(
    values: [(&str, Option<usize>); N],
) -> Result<[Cell<'static>; N], RowError> {
    let mut cells = [Cell::Null; N];
    for (cell, (column, value)) in cells.iter_mut().zip(values) {
        if let Some(value) = value {
            *cell = count(ELEMENTS_TABLE, column, value)?;
        }
    }
    Ok(cells)
}

/// The name `def` gives its component at 1-based `component`, if it defines it.
fn component_name(def: &ElementDef, component: usize) -> Option<&str> {
    def.composite.get(&component).map(|def| def.name.as_str())
}
