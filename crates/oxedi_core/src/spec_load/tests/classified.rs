//! Who classified each column: the package with a word, the structure for a
//! segment index or an envelope control element, nobody otherwise.

use crate::spec::*;
use crate::spec_load::*;
use crate::value::ElementType;
use crate::vocabulary::Phi;

/// A spec whose table `t` reads the `ST` of an enveloped transaction, one
/// column per element type plus its segment index and its control number;
/// `word` is written as the `phi` of every column, or nothing when empty.
fn envelope_spec(word: &str) -> Spec {
    let phi = if word.is_empty() {
        String::new()
    } else {
        format!(r#","phi":"{word}""#)
    };
    let column = |element: &str| format!(r#"{{"element":{element}{phi}}}"#);
    Spec::from_json(&format!(
        r#"{{"name":"t","loops":{{
            "GS":{{"trigger":{{"segment":"GS"}},"end":"GE","control":{{"opener_element":6,"closer_element":2,"count_element":1,"count":"children"}}}},
            "ST":{{"parent":"GS","trigger":{{"segment":"ST"}},"end":"SE","control":{{"opener_element":2,"closer_element":2,"count_element":1,"count":"segments"}}}}}},
            "segments":{{"ST":{{"elements":{{
                "1":{{"name":"text","type":"AN"}},
                "2":{{"name":"control","type":"AN"}},
                "3":{{"name":"day","type":"DT"}},
                "4":{{"name":"count","type":"N0"}},
                "5":{{"name":"amount","type":"R"}},
                "6":{{"name":"time","type":"TM"}}}}}}}},
            "tables":{{"t":{{"loops":["ST"],"segment":"ST","columns":{{
                "a_text":{},"b_control":{},"c_date":{},"d_integer":{},
                "e_decimal":{},"f_time":{},"g_index":{{"segment_index":true{phi}}}}}}}}}}}"#,
        column("1"),
        column("2"),
        column("3"),
        column("4"),
        column("5"),
        column("6"),
    ))
    .unwrap()
}

/// The columns of `envelope_spec`, in the order the table holds them.
const COLUMNS: [&str; 7] = [
    "a_text",
    "b_control",
    "c_date",
    "d_integer",
    "e_decimal",
    "f_time",
    "g_index",
];

/// Each column of `table` with its mask kind and who classified it.
fn classes(table: &TableDef) -> Vec<(&str, Option<Phi>, ClassifiedBy)> {
    let indices = 0..table.columns.len();
    indices
        .map(|i| {
            (
                table.columns[i].0.as_str(),
                table.phi(i),
                table.classified_by(i),
            )
        })
        .collect()
}

fn single_column(column: &str, seed: &str) -> Result<Spec, SpecError> {
    Spec::from_json(&format!(
        r#"{{"name":"t","loops":{{"A":{{"trigger":{{"segment":"AA"}}}}}},
            "segments":{{"AA":{{"elements":{{
                "1":{{"name":"text","type":"AN"}},
                "2":{{"name":"day","type":"DT"}}}}}}}},
            "tables":{{"t":{{"loops":["A"]{seed},"columns":{{"c":{column}}}}}}}}}"#
    ))
}

fn single(column: &str) -> (Option<Phi>, ClassifiedBy) {
    let spec = single_column(column, "").unwrap();
    let table = spec.table("t").unwrap();
    (table.phi(0), table.classified_by(0))
}

#[test]
fn clear_is_accepted_on_every_column_type() {
    let spec = envelope_spec("clear");
    let found = classes(spec.table("t").unwrap());
    let expected: Vec<_> = COLUMNS
        .iter()
        .map(|&name| (name, None, ClassifiedBy::Package))
        .collect();
    assert_eq!(found, expected);
    assert!(!spec.masks_anything());
}

#[test]
fn a_kind_written_by_the_package_is_classified_by_the_package() {
    let cases = [
        (r#"{"segment":"AA","element":1,"phi":"name"}"#, Phi::Name),
        (r#"{"segment":"AA","element":1,"phi":"id"}"#, Phi::Id),
        (r#"{"segment":"AA","element":2,"phi":"date"}"#, Phi::Date),
    ];
    for (column, kind) in cases {
        assert_eq!(
            single(column),
            (Some(kind), ClassifiedBy::Package),
            "{column}"
        );
    }
}

#[test]
fn a_column_nobody_wrote_is_classified_by_nobody_and_reads_as_before() {
    let spec = single_column(r#"{"segment":"AA","element":1}"#, "").unwrap();
    let table = spec.table("t").unwrap();
    assert_eq!(
        (table.phi(0), table.classified_by(0)),
        (None, ClassifiedBy::Nobody)
    );
    assert_eq!(table.classified_by(9), ClassifiedBy::Nobody);
    assert!(!spec.masks_anything());
}

#[test]
fn a_segment_index_or_control_column_is_classified_by_structure() {
    let spec = envelope_spec("");
    let found = classes(spec.table("t").unwrap());
    let by = |name| {
        let structure = matches!(name, "b_control" | "g_index");
        let by = if structure {
            ClassifiedBy::Structure
        } else {
            ClassifiedBy::Nobody
        };
        (name, None, by)
    };
    assert_eq!(found, COLUMNS.map(by));
}

#[test]
fn a_seed_written_clear_is_refused() {
    let error = single_column(
        r#"{"segment":"AA","element":1,"phi":"clear"}"#,
        r#","phi_seed":"c""#,
    )
    .unwrap_err();
    assert_eq!(
        error.to_string(),
        "table \"t\" column \"c\": \"phi_seed\" names column \"c\", which is not flagged \"phi\": \"id\"; flag it \"id\", name another \"id\" column, or set \"phi_seed\": null"
    );
}

#[test]
fn clear_survives_the_round_trip_to_json() {
    let text = r#"{"name":"t","loops":{"A":{"trigger":{"segment":"AA"}}},
        "segments":{"AA":{"elements":{"1":{"name":"text","type":"AN"}}}},
        "tables":{"t":{"loops":["A"],"columns":{
            "c":{"segment":"AA","element":1,"phi":"clear"}}}}}"#;
    let loaded = LoadedSpec::from_json(text).unwrap();
    let written = loaded.to_json().unwrap();
    let value: serde_json::Value = serde_json::from_str(&written).unwrap();
    assert_eq!(
        value["tables"]["t"]["columns"]["c"]["phi"], "clear",
        "{written}"
    );
    let back = LoadedSpec::from_json(&written).unwrap();
    assert_eq!(back.spec.tables(), loaded.spec.tables());
    let table = back.spec.table("t").unwrap();
    assert_eq!(table.classified_by(0), ClassifiedBy::Package);
}

#[test]
fn an_automatic_column_the_block_says_nothing_of_is_classified_by_nobody() {
    let professional = &Builtin::find("837", Version::V5010).unwrap().spec;
    let automatic = professional.automatic_tables().unwrap();
    assert!(!automatic.is_empty());
    let mut by_block = 0;
    for table in automatic {
        for (index, (name, source)) in table.columns.iter().enumerate() {
            if table.classified_by(index) == ClassifiedBy::Block {
                by_block += 1;
                continue;
            }
            let date = ColumnKind::Element(Some(ElementType::Dt));
            let had = if professional.column_kind(table, source) == date {
                Phi::Date
            } else {
                Phi::Id
            };
            let found = (table.phi(index), table.classified_by(index));
            assert_eq!(
                found,
                (Some(had), ClassifiedBy::Nobody),
                "{}.{name}",
                table.name
            );
        }
    }
    assert!(by_block > 0);
}
