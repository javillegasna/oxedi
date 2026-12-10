use std::sync::Arc;

use crate::api::{
    DateMode, EVERY_TABLE, Mask, Nested, NestedType, ReadOptions, TABLES_COLUMN, every_tables,
    every_type, read, table_columns,
};
use crate::column::{Cell, Table, Tables};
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

/// Whether `rows` has the shape `kind` declares: a column of its type, a
/// list whose offsets start at 0, never decrease and end at the child's
/// length, a struct whose fields are named in order and each as long as it.
fn fits(rows: &Nested<'_>, kind: &NestedType) -> bool {
    match (rows, kind) {
        (Nested::Column(data), NestedType::Column(column)) => data.kind() == *column,
        (Nested::List { offsets, child }, NestedType::List(item)) => {
            offsets.first() == Some(&0)
                && offsets.windows(2).all(|pair| pair[0] <= pair[1])
                && offsets.last() == Some(&child.len())
                && fits(child, item)
        }
        (Nested::Struct { rows, fields }, NestedType::Struct(types)) => {
            fields.len() == types.len()
                && fields
                    .iter()
                    .zip(types)
                    .all(|((name, field), (named, kind))| {
                        name == named && field.len() == *rows && fits(field, kind)
                    })
        }
        _ => false,
    }
}

#[test]
fn the_names_are_a_star_and_tables() {
    assert_eq!((EVERY_TABLE, TABLES_COLUMN), ("*", "tables"));
}

#[test]
fn the_type_has_one_list_of_row_structs_per_table_of_the_spec_edges_included() {
    let spec = Spec::builtin_835();
    let NestedType::Struct(fields) = every_type(&spec) else {
        panic!("the type is a struct");
    };
    let names: Vec<&str> = fields.iter().map(|(name, _)| name.as_str()).collect();
    let expected: Vec<&str> = spec.tables().iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names, expected);
    assert!(names.contains(&"edges"));
    for ((_, kind), table) in fields.iter().zip(spec.tables()) {
        let columns = table_columns(&spec, table).into_iter();
        let row = columns.map(|(name, kind)| (name, NestedType::Column(kind)));
        let row = NestedType::Struct(row.collect());
        assert_eq!(kind, &NestedType::List(Box::new(row)), "{}", table.name);
    }
}

#[test]
fn every_table_of_a_file_is_what_a_full_read_gives_and_fits_the_type_with_and_without_a_mask() {
    let mask = mask();
    for (at, bytes) in FILES.iter().enumerate() {
        for mask in [None, Some(&mask)] {
            let options = ReadOptions::<Arc<Spec>> {
                mask,
                ..ReadOptions::default()
            };
            let reading = read(*bytes, options).unwrap();
            let spec = reading.spec.spec();
            let tables = every_tables(spec, &reading.document, mask).unwrap();
            assert_eq!(tables, reading.tables, "file {at}, mask {}", mask.is_some());
            let row = Nested::of_tables(&tables);
            assert_eq!(row.len(), 1);
            assert!(fits(&row, &every_type(spec)), "file {at}");
        }
    }
}

#[test]
fn one_row_holds_each_table_as_a_list_of_all_its_rows() {
    let count = ColumnType::Int64 { scale: 0 };
    let mut claims = Table::new("claims", [("row".to_owned(), count)]);
    for row in 0..3 {
        claims.push_row(&[Cell::Int64(row)]).unwrap();
    }
    let empty = Table::new("edges", [("child".to_owned(), ColumnType::Binary)]);
    let tables = Tables::new(vec![claims, empty]);
    let Nested::Struct { rows: 1, fields } = Nested::of_tables(&tables) else {
        panic!("one row");
    };
    let lists: Vec<(&str, Vec<usize>, usize)> = (fields.iter())
        .map(|(name, list)| match list {
            Nested::List { offsets, child } => (*name, offsets.clone(), child.len()),
            other => panic!("{name} is a list: {other:?}"),
        })
        .collect();
    assert_eq!(lists, [("claims", vec![0, 3], 3), ("edges", vec![0, 0], 0)]);
}

#[test]
fn no_table_is_one_row_of_no_field() {
    let tables = Tables::new(Vec::new());
    let row = Nested::of_tables(&tables);
    assert_eq!((row.len(), row.is_empty()), (1, false));
    assert!(fits(&row, &NestedType::of_tables(Vec::new())));
}
