//! Tables over a loop under two parents: every copy gives rows and values.

use super::*;
use crate::spec::LoopId;
use crate::spec::test_support::two_parents_with;

/// A file whose first claim sits under the subscriber `b` and whose next two
/// sit under the patient `c`, each claim with its line but the last.
const FILE: &str = "ST~AA~BB~CM*A~LN~CC~CM*B~LN~CM*C~SE~";

/// The values of column `column` of table `table`, row by row, over [`FILE`].
fn column_texts(spec: &Spec, table: &str, column: &str) -> Vec<String> {
    let document = Document::with_delimiters(FILE.as_bytes(), delimiters()).unwrap();
    let (tables, _) = Processor::run(spec, &document, None);
    let table = tables.get(table).unwrap();
    let data = table.column(column).unwrap();
    (0..table.len())
        .map(|row| match data.get(row) {
            Some(Cell::Binary(bytes)) => String::from_utf8_lossy(bytes).into_owned(),
            other => format!("{other:?}"),
        })
        .collect()
}

#[test]
fn a_table_over_a_loop_under_two_parents_reads_rows_from_both() {
    let spec = two_parents_with(
        r#","tables":{"claims":{"loops":["claim"],"columns":{"id":{"segment":"CM","element":1}}}}"#,
    );
    assert_eq!(spec.table("claims").unwrap().loops, [LoopId(3), LoopId(4)]);
    assert_eq!(column_texts(&spec, "claims", "id"), ["A", "B", "C"]);
}

#[test]
fn a_column_above_reads_the_copy_over_its_anchor() {
    let spec = two_parents_with(
        r#","tables":{"lines":{"loops":["line"],"columns":{
            "claim":{"loop":"claim","segment":"CM","element":1}}}}"#,
    );
    assert_eq!(spec.table("lines").unwrap().loops, [LoopId(5), LoopId(6)]);
    assert_eq!(column_texts(&spec, "lines", "claim"), ["A", "B"]);
}
