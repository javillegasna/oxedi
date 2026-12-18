use std::collections::BTreeMap;

use crate::api::{
    ColumnClass, ColumnState, Decider, MaskedAs, classification, classification_table,
};
use crate::spec::{ClassifiedBy, Spec, TableSet, table_schema};
use crate::spec_load::{Builtin, Version};

const NOBODY: Decider = Decider::Column(ClassifiedBy::Nobody);

/// The class of `table.column` among `rows`.
fn class_of<'r>(rows: &'r [ColumnClass], table: &str, column: &str) -> &'r ColumnClass {
    let found = rows
        .iter()
        .find(|row| row.table == table && row.column == column);
    found.unwrap_or_else(|| panic!("{table}.{column}"))
}

/// One table `t` with a column of each type and no word, plus `n`, an
/// integer written `id`.
fn every_type() -> Spec {
    Spec::from_json(
        r#"{"name":"t","loops":{"A":{"trigger":{"segment":"AA"}}},
        "segments":{"AA":{"elements":{"1":{"name":"a","type":"AN"},"2":{"name":"b","type":"DT"},
            "3":{"name":"c","type":"N0"},"4":{"name":"d","type":"R"},"5":{"name":"e","type":"TM"}}}},
        "tables":{"t":{"loops":["A"],"columns":{"a":{"segment":"AA","element":1},
            "b":{"segment":"AA","element":2},"c":{"segment":"AA","element":3},
            "d":{"segment":"AA","element":4},"e":{"segment":"AA","element":5}}}}}"#,
    )
    .unwrap()
}

#[test]
fn classification_of_the_835_has_one_row_per_schema_column() {
    let spec = Spec::builtin_835();
    let rows = classification(&spec, TableSet::Declared).unwrap();
    let schema = (spec.tables().iter()).map(|table| table_schema(&spec, table).columns.len());
    assert_eq!(rows.len(), schema.sum::<usize>());
    let mut states = BTreeMap::new();
    let package = rows
        .iter()
        .filter(|row| row.by == Decider::Column(ClassifiedBy::Package));
    for row in package {
        *states
            .entry(row.state.masked_as().map(MaskedAs::word))
            .or_insert(0) += 1;
    }
    let expected = [
        (None, 48),
        (Some("date"), 6),
        (Some("id"), 13),
        (Some("name"), 3),
    ];
    assert_eq!(states, BTreeMap::from(expected));
    let structure = Decider::Column(ClassifiedBy::Structure);
    assert!(
        rows.iter()
            .all(|row| row.by == structure || row.by.word() == "package")
    );
}

#[test]
fn classification_kinds_follow_the_column_type() {
    let rows = classification(&every_type(), TableSet::Declared).unwrap();
    let found: Vec<_> = (rows.iter().filter(|row| row.by == NOBODY))
        .map(|row| (row.column.as_str(), row.state))
        .collect();
    let masked = ColumnState::Masked;
    let expected = [
        ("a", masked(MaskedAs::Id)),
        ("b", masked(MaskedAs::Date)),
        ("c", masked(MaskedAs::Empty)),
        ("d", masked(MaskedAs::Empty)),
        ("e", masked(MaskedAs::Empty)),
    ];
    assert_eq!(found, expected);
}

#[test]
fn classification_of_every_table_marks_party_values_by_row() {
    let professional = &Builtin::find("837", Version::V5010).unwrap().spec;
    let rows = classification(professional, TableSet::All).unwrap();
    let tables = professional.tables_of(TableSet::All).unwrap();
    let schema = tables
        .iter()
        .map(|table| table_schema(professional, table).columns.len());
    assert_eq!(rows.len(), schema.sum::<usize>());
    for row in rows
        .iter()
        .filter(|row| matches!(row.table.as_str(), "parties" | "party_ids"))
    {
        let by_row = matches!(row.column.as_str(), "name" | "first_name" | "id");
        let expected = match by_row {
            true => (ColumnState::ByRow, Decider::RowCodes),
            false => (ColumnState::Clear, Decider::Column(ClassifiedBy::Structure)),
        };
        assert_eq!(
            (row.state, row.by),
            expected,
            "{}.{}",
            row.table,
            row.column
        );
    }
    assert_eq!(class_of(&rows, "party_ids", "id").state, ColumnState::ByRow);
    let no_party = classification(&every_type(), TableSet::All).unwrap();
    assert!(no_party.iter().all(|row| row.table != "parties"));
    assert!(no_party.iter().any(|row| row.table == "A"));
}

#[test]
fn classification_says_who_decided() {
    let remittance = classification(&Spec::builtin_835(), TableSet::Declared).unwrap();
    let professional = &Builtin::find("837", Version::V5010).unwrap().spec;
    let automatic = classification(professional, TableSet::All).unwrap();
    let own = classification(&every_type(), TableSet::Declared).unwrap();
    let cases = [
        (
            class_of(&remittance, "payments", "trace_number"),
            "masked",
            Some("id"),
            "package",
        ),
        (
            class_of(&automatic, "2000A", "billing_provider_name_nm103"),
            "clear",
            None,
            "block",
        ),
        (
            class_of(&remittance, "claims", "row"),
            "clear",
            None,
            "structure",
        ),
        (class_of(&own, "t", "c"), "masked", Some("empty"), "nobody"),
    ];
    for (row, state, kind, by) in cases {
        let found = (
            row.state.word(),
            row.state.masked_as().map(MaskedAs::word),
            row.by.word(),
        );
        assert_eq!(found, (state, kind, by), "{}.{}", row.table, row.column);
    }
}

#[test]
fn the_classification_table_holds_the_words() {
    let rows = classification(&every_type(), TableSet::Declared).unwrap();
    let table = classification_table(&rows).unwrap();
    let header =
        "table: binary | column: binary | type: binary | state: binary | kind: binary | by: binary";
    assert_eq!(table.header(), header);
    let rendered: Vec<String> = (0..table.len())
        .filter_map(|row| table.render_row(row))
        .collect();
    assert_eq!(rendered[0], "t | row | integer | clear | ∅ | structure");
    assert_eq!(rendered[3], "t | b | date | masked | date | nobody");
    assert_eq!(rendered[6], "t | e | time | masked | empty | nobody");
    assert_eq!(rendered.len(), rows.len());
}
