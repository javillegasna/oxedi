use crate::column::{Cell, CellError, Column, ColumnData, ListCell, NestedType};
use crate::value::ColumnType;

fn texts(values: &[&str]) -> ColumnData {
    let mut data = ColumnData::new(ColumnType::Binary);
    for value in values {
        data.push(Cell::Binary(value.as_bytes())).unwrap();
    }
    data
}

fn pair() -> NestedType {
    NestedType::Struct(vec![
        ("name".to_owned(), ColumnType::Binary.into()),
        ("day".to_owned(), ColumnType::Date32.into()),
    ])
}

/// A list column of the lists given; `None` is a null row.
fn lists(rows: &[Option<&[&str]>]) -> ColumnData {
    let mut data = ColumnData::new(NestedType::list_of(ColumnType::Binary));
    for row in rows {
        match row {
            Some(values) => data.push(Cell::List(ListCell::of(&texts(values)))).unwrap(),
            None => data.push_null(),
        }
    }
    data
}

#[test]
fn a_list_column_keeps_each_rows_items() {
    let data = lists(&[Some(&["a", "", "b"]), None, Some(&[]), Some(&["c"])]);
    let Column::List { offsets, items } = data.column() else {
        panic!("not a list column");
    };
    assert_eq!(offsets, &[0, 3, 3, 3, 4]);
    assert_eq!(**items, texts(&["a", "", "b", "c"]));
    assert_eq!(data.null_count(), 1);
    let shown: Vec<_> = (0..5).map(|row| data.render(row)).collect();
    let shown: Vec<_> = shown.iter().map(Option::as_deref).collect();
    assert_eq!(
        shown,
        [Some("[a, , b]"), Some("∅"), Some("[]"), Some("[c]"), None]
    );
    let Some(Cell::List(last)) = data.get(3) else {
        panic!("row 3 is not a list");
    };
    assert_eq!(last.len(), 1);
    assert!(!last.is_empty());
    assert_eq!(last.iter().collect::<Vec<_>>(), [Cell::Binary(b"c")]);
}

#[test]
fn a_struct_column_keeps_a_cell_per_field() {
    let mut data = ColumnData::new(pair());
    data.push_fields(&[Cell::Binary(b"x"), Cell::Date32(1)])
        .unwrap();
    data.push_fields(&[Cell::Null, Cell::Null]).unwrap();
    data.push_null();
    assert_eq!(data.kind(), pair());
    let shown: Vec<_> = (0..3).map(|row| data.render(row).unwrap()).collect();
    assert_eq!(
        shown,
        ["{name: x, day: 1970-01-02}", "{name: ∅, day: ∅}", "∅"]
    );
    let Some(Cell::Struct(first)) = data.get(0) else {
        panic!("row 0 is not a struct");
    };
    assert_eq!(
        first.iter().collect::<Vec<_>>(),
        [Cell::Binary(b"x"), Cell::Date32(1)]
    );
    assert!(!first.is_empty());
    assert!(matches!(data.get(1), Some(Cell::Struct(cell)) if cell.is_empty()));
}

#[test]
fn a_refused_row_of_fields_appends_none() {
    let mut data = ColumnData::new(pair());
    let mismatched = data.push_fields(&[Cell::Binary(b"x"), Cell::Int64(1)]);
    assert!(matches!(mismatched, Err(CellError::TypeMismatch { .. })));
    assert_eq!(
        data.push_fields(&[Cell::Null]).unwrap_err().to_string(),
        "a struct<name: binary, day: date32> column cannot hold a struct value (1 fields)"
    );
    assert_eq!(data, ColumnData::new(pair()));
}

#[test]
fn a_list_of_other_items_is_refused() {
    let mut data = lists(&[Some(&["a"])]);
    let numbers = ColumnData::new(ColumnType::Int64 { scale: 0 });
    let err = data.push(Cell::List(ListCell::of(&numbers))).unwrap_err();
    assert_eq!(
        err.to_string(),
        "a list<binary> column cannot hold a list value (0 items)"
    );
    assert_eq!(data, lists(&[Some(&["a"])]));
}
