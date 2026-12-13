//! The `segments` table: one row per piece of the document.

use super::choice::SegmentChoice;
use super::file::{count, owned};
use crate::column::{Cell, RowError, Table};
use crate::document::{Document, Span};
use crate::engine::{Event, Instance, LoopEngine};
use crate::mask::Mask;
use crate::segment::Segment;
use crate::spec::{ReservedTable, Spec};
use crate::value::ColumnType;

/// The name of the table.
pub const SEGMENTS_TABLE: &str = ReservedTable::Segments.name();

/// The column that holds the piece's original bytes; a masked read has none.
pub const RAW_COLUMN: &str = "raw";

/// The table's columns, in order. Text is the bytes of an identifier, of the
/// piece or of a loop name.
const COLUMNS: [(&str, ColumnType); 7] = [
    ("segment", ColumnType::Int64 { scale: 0 }),
    ("id", ColumnType::Binary),
    ("start", ColumnType::Int64 { scale: 0 }),
    ("end", ColumnType::Int64 { scale: 0 }),
    (RAW_COLUMN, ColumnType::Binary),
    ("loop", ColumnType::Binary),
    ("loop_ordinal", ColumnType::Int64 { scale: 0 }),
];

/// The columns of the `segments` table: name and type. A read with a `mask`
/// has no `raw` column.
pub fn segments_columns(mask: Option<&Mask>) -> Vec<(String, ColumnType)> {
    owned(
        COLUMNS
            .iter()
            .filter(|(name, _)| !(mask.is_some() && *name == RAW_COLUMN)),
    )
}

/// The `segments` table of `document`: a row per piece `segments` chooses, in
/// document order, so that `segment` is the index diagnostics use, and with
/// every piece chosen the `raw` cells joined are the file and `start` and
/// `end` (one past the last byte) tile it. `id` is NULL
/// for a piece with no identifier. `loop` and `loop_ordinal` name the loop
/// instance that holds the piece as `edges` names one, from one pass of the
/// loop engine over `spec`; NULL for a piece no loop holds. The pass reads the
/// pieces before the chosen ones too, since each one's loop depends on them,
/// and stops at the last chosen. A `mask` leaves out the `raw` column.
pub fn segments_table(
    spec: &Spec,
    document: &Document<'_>,
    segments: SegmentChoice,
    mask: Option<&Mask>,
) -> Result<Table, RowError> {
    let chosen = segments.indexes(document.len());
    let mut table = Table::new(SEGMENTS_TABLE, segments_columns(mask));
    let mut engine = LoopEngine::new(spec);
    let mut cells = Vec::with_capacity(COLUMNS.len());
    // One segment buffer for the whole pass: each piece is parsed into the
    // previous one's element vectors.
    let mut segment = Segment::empty();
    for (at, span) in document.spans().enumerate().take(chosen.end) {
        if !document.segment_into(at, &mut segment) {
            break;
        }
        // Every piece up to the last chosen moves the engine; only the
        // chosen ones give a row.
        let holder = holder(engine.feed(&segment));
        if chosen.contains(&at) {
            cells.clear();
            row_cells(&mut cells, spec, &segment, &span, holder, mask.is_none())?;
            table.push_row(&cells)?;
        }
    }
    Ok(table)
}

/// Appends the cells of a piece's row to `cells`: its position, its bytes
/// when `raw` is set, and the loop instance `holder` that holds it.
fn row_cells<'a>(
    cells: &mut Vec<Cell<'a>>,
    spec: &'a Spec,
    segment: &Segment<'a>,
    span: &Span,
    holder: Option<Instance>,
    raw: bool,
) -> Result<(), RowError> {
    cells.extend(position_cells(segment, span)?);
    if raw {
        cells.push(Cell::Binary(segment.raw));
    }
    cells.extend(loop_cells(spec, holder)?);
    Ok(())
}

/// The `segment`, `id` (NULL when empty), `start` and `end` cells of a piece.
fn position_cells<'a>(segment: &Segment<'a>, span: &Span) -> Result<[Cell<'a>; 4], RowError> {
    let id = Some(segment.id).filter(|id| !id.is_empty());
    Ok([
        count(SEGMENTS_TABLE, "segment", segment.index)?,
        id.map_or(Cell::Null, Cell::Binary),
        count(SEGMENTS_TABLE, "start", span.raw.start)?,
        count(SEGMENTS_TABLE, "end", span.raw.end)?,
    ])
}

/// The instance that holds the segment a step fed, when one does.
fn holder(events: &[Event]) -> Option<Instance> {
    events.iter().find_map(|event| match *event {
        Event::Captured { instance, .. } => Some(instance),
        _ => None,
    })
}

/// The `loop` and `loop_ordinal` cells of a piece: the name and 1-based
/// ordinal of the instance that holds it, or two NULLs.
fn loop_cells(spec: &Spec, holder: Option<Instance>) -> Result<[Cell<'_>; 2], RowError> {
    let Some(instance) = holder else {
        return Ok([Cell::Null, Cell::Null]);
    };
    let name = Cell::Binary(spec.loop_name(instance.loop_id).as_bytes());
    let ordinal = count(SEGMENTS_TABLE, "loop_ordinal", instance.ordinal_in_stream)?;
    Ok([name, ordinal])
}
