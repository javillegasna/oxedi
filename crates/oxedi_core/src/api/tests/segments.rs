use std::collections::HashSet;

use crate::api::{
    DateMode, Mask, RAW_COLUMN, SEGMENTS_TABLE, SegmentChoice, read_tables, segments_columns,
    segments_table,
};
use crate::column::{Cell, Table};
use crate::document::Document;
use crate::spec::Spec;
use crate::value::ColumnType;

const SAMPLE: &[u8] = include_bytes!("../../../tests/fixtures/balanced_5010_sample.txt");
const ISA: &str = "ISA*00*          *00*          *ZZ*ACMEPAYER      *ZZ*SUNRISECLINIC  *240110*0900*^*00501*000000101*0*T*:~";

fn mask() -> Mask {
    Mask::new(b"a key of sixteen bytes or more", DateMode::Keep).unwrap()
}

fn table_of(bytes: &[u8], mask: Option<&Mask>) -> Table {
    let document = Document::parse(bytes).unwrap();
    segments_table(&Spec::builtin_835(), &document, SegmentChoice::Every, mask).unwrap()
}

/// Row `at` as one line, NULL as `∅`.
fn line(table: &Table, at: usize) -> String {
    table.render_row(at).unwrap()
}

#[test]
fn the_columns_are_seven_in_order_and_a_mask_drops_raw() {
    let (text, count) = (ColumnType::Binary, ColumnType::Int64 { scale: 0 });
    let kinds = [count, text, count, count, text, text, count];
    let names = "segment id start end raw loop loop_ordinal";
    let all = names.split(' ').map(str::to_owned).zip(kinds);
    assert_eq!(segments_columns(None), all.clone().collect::<Vec<_>>());
    let without_raw = all.filter(|(name, _)| name != RAW_COLUMN);
    assert_eq!(
        segments_columns(Some(&mask())),
        without_raw.collect::<Vec<_>>()
    );
}

#[test]
fn the_pieces_are_literal_rows_with_their_loop_and_the_line_break_alone_keeps_its_row() {
    let table = table_of(SAMPLE, None);
    assert_eq!((table.name(), table.len()), (SEGMENTS_TABLE, 63));
    assert_eq!(
        line(&table, 0),
        format!("0 | ISA | 0 | 106 | {ISA} | interchange | 1")
    );
    assert!(line(&table, 1).starts_with("1 | GS | 106 | 170 | \nGS*HP*"));
    let clp = line(&table, 17);
    assert!(
        clp.starts_with("17 | CLP | 549 | 591 | \nCLP*CLM1001*") && clp.ends_with(" | 2100 | 1")
    );
    assert_eq!(line(&table, 62), "62 | ∅ | 1596 | 1597 | \n | ∅ | ∅");
}

#[test]
fn the_raw_cells_joined_are_the_file_and_the_ranges_tile_it() {
    let table = table_of(SAMPLE, None);
    let raw = table.column(RAW_COLUMN).unwrap();
    let joined: Vec<u8> = (0..table.len())
        .flat_map(|at| match raw.get(at) {
            Some(Cell::Binary(bytes)) => bytes.to_vec(),
            other => panic!("not bytes: {other:?}"),
        })
        .collect();
    assert_eq!(joined, SAMPLE);
    let mut end = 0;
    for at in 0..table.len() {
        let row = line(&table, at);
        let parts: Vec<_> = row.split(" | ").collect();
        assert_eq!((parts[0].parse(), parts[2].parse()), (Ok(at), Ok(end)));
        end = parts[3].parse().unwrap();
    }
    assert_eq!(end, SAMPLE.len());
}

#[test]
fn an_empty_piece_has_a_row_without_an_id_and_the_raw_cells_still_join_to_the_input() {
    let input = format!("{ISA}~~");
    let table = table_of(input.as_bytes(), None);
    assert_eq!(table.len(), 3);
    assert_eq!(
        line(&table, 1),
        format!("1 | ∅ | {} | {} | ~ | ∅ | ∅", ISA.len(), ISA.len() + 1)
    );
    let raw = table.column(RAW_COLUMN).unwrap();
    let joined: Vec<u8> = (0..table.len())
        .filter_map(|at| match raw.get(at) {
            Some(Cell::Binary(bytes)) => Some(bytes.to_vec()),
            _ => None,
        })
        .flatten()
        .collect();
    assert_eq!(joined, input.as_bytes());
}

#[test]
fn a_segment_no_loop_holds_has_no_loop() {
    let table = table_of(format!("{ISA}ZZZ*1~").as_bytes(), None);
    assert_eq!(line(&table, 1), "1 | ZZZ | 106 | 112 | ZZZ*1~ | ∅ | ∅");
}

#[test]
fn a_masked_read_has_no_raw_column_and_the_other_columns_are_unchanged() {
    let masked = table_of(SAMPLE, Some(&mask()));
    assert!(masked.column(RAW_COLUMN).is_none());
    assert_eq!(line(&masked, 17), "17 | CLP | 549 | 591 | 2100 | 1");
    assert_eq!(line(&masked, 62), "62 | ∅ | 1596 | 1597 | ∅ | ∅");
}

#[test]
fn every_child_instance_of_the_edges_table_is_a_loop_and_ordinal_of_a_segment() {
    let spec = Spec::builtin_835();
    let document = Document::parse(SAMPLE).unwrap();
    let (edges, _) = read_tables(&document, &spec, &["edges"], None).unwrap();
    let edges = edges.get("edges").unwrap();
    let table = segments_table(&spec, &document, SegmentChoice::Every, None).unwrap();
    let (names, ordinals) = (table.column("loop"), table.column("loop_ordinal"));
    let (names, ordinals) = (names.unwrap(), ordinals.unwrap());
    let held: HashSet<String> = (0..table.len())
        .map(|at| {
            format!(
                "{} | {}",
                names.render(at).unwrap(),
                ordinals.render(at).unwrap()
            )
        })
        .collect();
    assert_eq!(edges.len(), 14);
    for at in 0..edges.len() {
        let row = line(edges, at);
        let child = row.split(" | ").take(2).collect::<Vec<_>>().join(" | ");
        assert!(held.contains(&child), "{row}");
    }
}
