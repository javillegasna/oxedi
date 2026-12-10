use std::sync::Arc;

use crate::api::{
    DateMode, EVERY_TABLE, Mask, NestedType, ROW_COLUMN, ReadOptions, TABLES_COLUMN, every_tables,
    every_type, read,
};
use crate::column::Column;
use crate::spec::Spec;
use crate::value::ColumnType;

const FILES: [&[u8]; 4] = [
    include_bytes!("../../../tests/fixtures/balanced_5010_sample.txt"),
    include_bytes!("../../../tests/fixtures/balanced_4010_sample.txt"),
    include_bytes!("../../../tests/fixtures/masked_findings_5010_sample.txt"),
    include_bytes!("../../../tests/fixtures/837p/hierarchy_faults.837"),
];

fn mask() -> Mask {
    Mask::new(b"a key of sixteen bytes or more", DateMode::Year).unwrap()
}

/// The columns of the row struct of field `table`, when it is a list of one.
fn row_columns<'t>(fields: &'t [(String, NestedType)], table: &str) -> &'t [(String, NestedType)] {
    let field = fields.iter().find(|(name, _)| name == table);
    let Some((_, NestedType::List(row))) = field else {
        panic!("{table} is a list: {field:?}");
    };
    let NestedType::Struct(columns) = row.as_ref() else {
        panic!("{table} lists structs: {row:?}");
    };
    columns
}

#[test]
fn the_names_are_a_star_and_tables() {
    assert_eq!((EVERY_TABLE, TABLES_COLUMN), ("*", "tables"));
}

#[test]
fn the_835_type_lists_the_rows_of_claims_and_of_edges_last() {
    let NestedType::Struct(fields) = every_type(&Spec::builtin_835()) else {
        panic!("the type is a struct");
    };
    let (text, count) = (ColumnType::Binary, ColumnType::Int64 { scale: 0 });
    assert_eq!(fields.last().map(|(name, _)| name.as_str()), Some("edges"));
    let edges = row_columns(&fields, "edges");
    assert_eq!(
        edges.get(..2),
        Some(
            &[
                ("child_loop".to_owned(), NestedType::Column(text)),
                ("child_ordinal".to_owned(), NestedType::Column(count)),
            ][..]
        )
    );
    assert_eq!(
        edges.last(),
        Some(&("kind".to_owned(), NestedType::Column(text)))
    );
    let claims = row_columns(&fields, "claims");
    assert_eq!(
        claims.first(),
        Some(&(ROW_COLUMN.to_owned(), NestedType::Column(count)))
    );
}

#[test]
fn every_table_of_a_file_is_a_full_read_spelled_out_with_and_without_a_mask() {
    let mask = mask();
    for (at, bytes) in FILES.iter().enumerate() {
        for mask in [None, Some(&mask)] {
            let options = ReadOptions::<Arc<Spec>> {
                mask,
                ..ReadOptions::default()
            };
            let mut reading = read(*bytes, options).unwrap();
            reading.tables.spell_out().unwrap();
            let spec = reading.spec.spec();
            let tables = every_tables(spec, &reading.document, mask).unwrap();
            assert_eq!(tables, reading.tables, "file {at}, mask {}", mask.is_some());
            let columns = tables.iter().flat_map(|table| table.columns());
            let coded = columns.filter(|(_, data)| matches!(data.column(), Column::Coded { .. }));
            assert_eq!(coded.count(), 0, "file {at}");
        }
    }
}
