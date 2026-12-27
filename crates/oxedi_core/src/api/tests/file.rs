use crate::api::{FILE_TABLE, file_columns, file_table};
use crate::column::{Cell, RowError, Table};
use crate::document::Document;
use crate::spec_load::{Builtin, Version};
use crate::value::ColumnType;

const FIVE_TEN: &[u8] = include_bytes!("../../../tests/fixtures/balanced_5010_sample.txt");
const FOUR_TEN: &[u8] = include_bytes!("../../../tests/fixtures/balanced_4010_sample.txt");

fn row(table: &Table) -> Vec<Cell<'_>> {
    (table.columns().iter())
        .map(|(_, data)| data.get(0).unwrap())
        .collect()
}

fn built_in(version: Version) -> &'static Builtin {
    Builtin::find("835", version).unwrap()
}

#[test]
fn the_columns_are_nine_in_order() {
    let (text, count) = (ColumnType::Binary, ColumnType::Int64 { scale: 0 });
    let kinds = [text, text, count, count, text, text, text, text, text];
    let names =
        "spec_version transaction_set segments bytes element component segment repetition guide";
    let expected = names.split(' ').map(str::to_owned).zip(kinds);
    assert_eq!(file_columns(), expected.collect::<Vec<_>>());
}

#[test]
fn a_built_in_gives_its_version_set_and_guide_with_the_files_delimiters() {
    let document = Document::parse(FIVE_TEN).unwrap();
    let table = file_table(Some(built_in(Version::V5010)), &document).unwrap();
    assert_eq!((table.name(), table.len()), (FILE_TABLE, 1));
    assert_eq!(
        row(&table),
        [
            Cell::Binary(b"5010"),
            Cell::Binary(b"835"),
            Cell::Int64(62),
            Cell::Int64(1597),
            Cell::Binary(b"*"),
            Cell::Binary(b":"),
            Cell::Binary(b"~"),
            Cell::Binary(b"^"),
            Cell::Binary(b"X221A1"),
        ]
    );
}

#[test]
fn a_line_break_alone_at_the_end_is_not_a_segment() {
    let ends_in_break = Document::parse(FIVE_TEN).unwrap();
    let trimmed = Document::parse(FIVE_TEN.strip_suffix(b"\n").unwrap()).unwrap();
    assert_eq!((ends_in_break.len(), trimmed.len()), (63, 62));
    for document in [ends_in_break, trimmed] {
        let table = file_table(None, &document).unwrap();
        assert_eq!(row(&table)[2], Cell::Int64(62));
    }
}

#[test]
fn a_file_without_a_repetition_delimiter_has_a_null_one() {
    let document = Document::parse(FOUR_TEN).unwrap();
    let table = file_table(Some(built_in(Version::V4010)), &document).unwrap();
    assert_eq!(
        row(&table),
        [
            Cell::Binary(b"4010"),
            Cell::Binary(b"835"),
            Cell::Int64(61),
            Cell::Int64(1470),
            Cell::Binary(b"*"),
            Cell::Binary(b":"),
            Cell::Binary(b"~"),
            Cell::Null,
            Cell::Binary(b"X091A1"),
        ]
    );
}

#[test]
fn a_spec_that_is_no_built_in_declares_no_version_set_or_guide() {
    let document = Document::parse(FIVE_TEN).unwrap();
    let table = file_table(None, &document).unwrap();
    let cells = row(&table);
    assert_eq!([&cells[0], &cells[1], &cells[8]], [&Cell::Null; 3]);
    assert_eq!(cells[4], Cell::Binary(b"*"));
}

#[test]
fn a_count_past_i64_names_its_column() {
    let error = super::super::file::count(FILE_TABLE, "bytes", usize::MAX).unwrap_err();
    assert!(matches!(error, RowError::Cell { ref column, .. } if column == "bytes"));
}
