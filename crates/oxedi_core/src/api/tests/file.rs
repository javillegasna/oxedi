use std::sync::Arc;

use crate::api::{ChosenSpec, FILE_TABLE, file_table};
use crate::column::{Cell, RowError};
use crate::document::Document;
use crate::spec::Spec;
use crate::spec_load::Builtin;

const FIVE_TEN: &[u8] = include_bytes!("../../../tests/fixtures/balanced_5010_sample.txt");
const FOUR_TEN: &[u8] = include_bytes!("../../../tests/fixtures/balanced_4010_sample.txt");

fn row(table: &crate::column::Table) -> Vec<Cell<'_>> {
    table
        .columns()
        .iter()
        .map(|(_, data)| data.get(0).unwrap())
        .collect()
}

fn builtin_of(document: &Document<'_>) -> ChosenSpec {
    ChosenSpec::Builtin(Builtin::select(document.segments()))
}

#[test]
fn a_file_with_a_repetition_delimiter_gives_its_delimiters_and_size() {
    let document = Document::parse(FIVE_TEN).unwrap();
    let table = file_table(&builtin_of(&document), &document).unwrap();
    assert_eq!((table.name(), table.len()), (FILE_TABLE, 1));
    assert_eq!(table.columns()[0].0, "spec_version");
    assert_eq!(
        row(&table),
        [
            Cell::Binary(b"5010"),
            Cell::Binary(b"835"),
            Cell::Int64(i64::try_from(document.len()).unwrap()),
            Cell::Int64(i64::try_from(FIVE_TEN.len()).unwrap()),
            Cell::Binary(b"*"),
            Cell::Binary(b":"),
            Cell::Binary(b"~"),
            Cell::Binary(b"^"),
        ]
    );
}

#[test]
fn a_file_without_a_repetition_delimiter_has_a_null_one() {
    let document = Document::parse(FOUR_TEN).unwrap();
    let table = file_table(&builtin_of(&document), &document).unwrap();
    let cells = row(&table);
    assert_eq!(cells[0], Cell::Binary(b"4010"));
    assert_eq!(cells[7], Cell::Null);
}

#[test]
fn a_given_built_in_spec_is_known_by_its_version() {
    let document = Document::parse(FOUR_TEN).unwrap();
    let chosen = ChosenSpec::Given(Arc::clone(&Builtin::fallback().spec));
    let table = file_table(&chosen, &document).unwrap();
    let cells = row(&table);
    assert_eq!(
        (&cells[0], &cells[1]),
        (&Cell::Binary(b"5010"), &Cell::Binary(b"835"))
    );
}

#[test]
fn a_composed_spec_declares_no_version_or_transaction_set() {
    let document = Document::parse(FIVE_TEN).unwrap();
    let chosen = ChosenSpec::Given(Arc::new(Spec::builtin_835()));
    let table = file_table(&chosen, &document).unwrap();
    let cells = row(&table);
    assert_eq!((&cells[0], &cells[1]), (&Cell::Null, &Cell::Null));
    assert_eq!(cells[4], Cell::Binary(b"*"));
}

#[test]
fn a_count_past_i64_names_its_column() {
    let error = super::super::file::count(FILE_TABLE, "bytes", usize::MAX).unwrap_err();
    assert!(matches!(error, RowError::Cell { ref column, .. } if column == "bytes"));
}
