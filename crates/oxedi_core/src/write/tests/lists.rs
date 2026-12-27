//! Lists written with no envelope, so with no repetition separator.

use crate::column::{Cell, ColumnData, ListCell, NestedType, Table, Tables};
use crate::spec::Spec;
use crate::value::ColumnType;
use crate::write::{Envelope, write_with_findings};

const SPEC: &str = r#"{"name":"t","loops":{"a":{"trigger":{"segment":"AA"},"occurrences":
    {"aa":{"segment":"AA","pos":1,"max":1},"bb":{"segment":"BB","pos":2,"max":1}}}},"segments":{
    "AA":{"elements":{"1":{"name":"id","type":"AN"}}},
    "BB":{"elements":{"1":{"name":"amount","type":"R","max_repetitions":3}}}},
    "tables":{"t":{"loops":["a"],"columns":{
        "id":{"segment":"AA","element":1},"amounts":{"segment":"BB","element":1}}}}}"#;

/// The file and the findings of one row per list of amounts, in cents.
fn written(rows: &[&[i128]]) -> (String, Vec<String>) {
    let spec = Spec::from_json(SPEC).unwrap();
    let kind = ColumnType::Decimal128 {
        precision: 38,
        scale: 2,
    };
    let columns = [
        ("id".to_owned(), ColumnData::new(ColumnType::Binary)),
        (
            "amounts".to_owned(),
            ColumnData::new(NestedType::list_of(kind)),
        ),
    ];
    let mut table = Table::with_columns("t", columns);
    for cents in rows {
        let mut items = ColumnData::new(kind);
        for &value in *cents {
            items.push(Cell::Decimal128(value)).unwrap();
        }
        let cells = [Cell::Binary(b"X"), Cell::List(ListCell::of(&items))];
        table.push_row(&cells).unwrap();
    }
    let envelope = Envelope::new("ZZ", "S", "ZZ", "R", 0, 0);
    let (bytes, findings) =
        write_with_findings(&spec, &Tables::new(vec![table]), &envelope).unwrap();
    let findings = findings.iter().map(ToString::to_string).collect();
    (String::from_utf8(bytes).unwrap(), findings)
}

#[test]
fn only_a_list_of_several_items_needs_a_separator() {
    let (text, findings) = written(&[&[1250, 100], &[1250], &[]]);
    assert_eq!(text, "AA*X~BB~AA*X~BB*12.5~AA*X~");
    assert_eq!(
        findings,
        [
            "table \"t\" row index 0 column \"amounts\" holds [12.50, 1.00], which BB01 cannot hold: an element holds one value, and the interchange has no repetition separator to write several"
        ]
    );
}
