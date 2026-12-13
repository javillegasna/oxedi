//! The `elements` table against the segment parser over all files, read with
//! and without a release byte: the same pieces, and ranges that tile each
//! segment's text.

mod common;

use oxedi_core::api::{
    Cell, Document, Element, Segment, SegmentChoice, Spec, Table, elements_table,
};

/// A row without its place: kind, element, component and value.
type Piece = (String, Option<i64>, Option<i64>, Option<Vec<u8>>);

/// A row of `table` as its cells, in column order.
fn cells(table: &Table, row: usize) -> Vec<Cell<'_>> {
    let columns = table.columns().iter();
    columns
        .map(|(_, column)| column.get(row).unwrap())
        .collect()
}

fn number(cell: &Cell<'_>) -> Option<i64> {
    match cell {
        Cell::Int64(value) => Some(*value),
        Cell::Null => None,
        other => panic!("not an integer: {other:?}"),
    }
}

fn bytes(cell: &Cell<'_>) -> Option<Vec<u8>> {
    match cell {
        Cell::Binary(value) => Some(value.to_vec()),
        Cell::Null => None,
        other => panic!("not bytes: {other:?}"),
    }
}

fn piece(kind: &str, element: usize, component: Option<usize>, value: Option<&[u8]>) -> Piece {
    let number = |at: usize| i64::try_from(at).unwrap();
    let element = Some(element).filter(|at| *at > 0).map(number);
    (
        kind.to_owned(),
        element,
        component.map(number),
        value.map(<[u8]>::to_vec),
    )
}

/// The pieces the segment parser gives for `segment`; none for an empty one.
fn parsed(segment: &Segment<'_>) -> Vec<Piece> {
    if segment.is_empty() {
        return Vec::new();
    }
    let mut pieces = vec![piece("id", 0, None, Some(segment.id))];
    for (at, element) in segment.elements.iter().enumerate() {
        match element {
            Element::Simple(value) => pieces.push(piece("simple", at + 1, None, Some(value))),
            Element::Composite(parts) => {
                pieces.push(piece("composite", at + 1, None, None));
                let parts = parts.iter().enumerate();
                pieces.extend(
                    parts.map(|(part, value)| {
                        piece("component", at + 1, Some(part + 1), Some(value))
                    }),
                );
            }
        }
    }
    pieces
}

/// Checks the rows of one segment, `rows`, against the parser and that their
/// ranges tile `body`, the range of the segment's text: one delimiter byte
/// between two elements, and between two components of a composite.
fn check_segment(
    what: &str,
    rows: &[Vec<Cell<'_>>],
    segment: &Segment<'_>,
    body: std::ops::Range<usize>,
) {
    let found: Vec<Piece> = rows
        .iter()
        .map(|row| {
            (
                String::from_utf8(bytes(&row[1]).unwrap()).unwrap(),
                number(&row[2]),
                number(&row[3]),
                bytes(&row[6]),
            )
        })
        .collect();
    assert_eq!(found, parsed(segment), "{what}");
    let range = |row: &Vec<Cell<'_>>| (number(&row[4]).unwrap(), number(&row[5]).unwrap());
    let whole = |at: usize| i64::try_from(at).unwrap();
    // `next` is where the next element starts, `inner` where the next
    // component does, and `open` the end of the composite being read.
    let (mut next, mut inner, mut open) = (whole(body.start), 0, None);
    for (row, (kind, ..)) in rows.iter().zip(&found) {
        let (start, end) = range(row);
        if kind == "component" {
            assert_eq!(
                start, inner,
                "{what}: a component starts after the one before"
            );
            inner = end + 1;
            continue;
        }
        assert_eq!(
            open.unwrap_or(inner - 1),
            inner - 1,
            "{what}: the components end with their composite"
        );
        assert_eq!(start, next, "{what}: a piece starts after the one before");
        (next, inner) = (end + 1, start);
        open = (kind == "composite").then_some(end);
    }
    if !rows.is_empty() {
        assert_eq!(
            open.unwrap_or(inner - 1),
            inner - 1,
            "{what}: the components end with their composite"
        );
        assert_eq!(
            next - 1,
            whole(body.end),
            "{what}: the pieces end with the text"
        );
    }
}

#[test]
fn the_rows_are_the_parsed_pieces_and_tile_each_segment_with_and_without_a_release_byte() {
    let spec = Spec::builtin_835();
    for (name, bytes, delims) in common::all_files() {
        for release in [None, Some(b'?'), Some(b'0'), Some(b'E')] {
            let delims = release.map_or(delims, |byte| delims.with_release(byte));
            let document = Document::with_delimiters(&bytes, delims).unwrap();
            let table = elements_table(&spec, &document, SegmentChoice::Every, None).unwrap();
            let rows: Vec<_> = (0..table.len()).map(|row| cells(&table, row)).collect();
            let mut rest = rows.as_slice();
            for (at, segment) in document.segments().enumerate() {
                let index = Cell::Int64(i64::try_from(at).unwrap());
                let count = rest.iter().take_while(|row| row[0] == index).count();
                let (own, after) = rest.split_at(count);
                let what = format!("{name} segment {at} release {release:?}");
                check_segment(&what, own, &segment, document.span(at).unwrap().body);
                rest = after;
            }
            assert!(rest.is_empty(), "{name}: rows past the last segment");
        }
    }
}
