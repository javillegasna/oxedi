//! Who classified each column: the package with a word, the structure for a
//! segment index or an envelope control element, nobody otherwise; a mask
//! hides a column nobody classified by its type.

use crate::column::Table;
use crate::delimiters::Delimiters;
use crate::document::Document;
use crate::mask::Mask;
use crate::process::Processor;
use crate::spec::*;
use crate::spec_load::*;
use crate::value::ElementType;
use crate::vocabulary::{DateMode, Phi};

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
fn a_column_nobody_wrote_is_classified_by_nobody_and_masked_by_its_type() {
    let spec = envelope_spec("");
    let found = classes(spec.table("t").unwrap());
    let expected = COLUMNS.map(|name| match name {
        "b_control" | "g_index" => (name, None, ClassifiedBy::Structure),
        "c_date" => (name, Some(Phi::Date), ClassifiedBy::Nobody),
        _ => (name, Some(Phi::Id), ClassifiedBy::Nobody),
    });
    assert_eq!(found, expected);
    let spec = single_column(r#"{"segment":"AA","element":1}"#, "").unwrap();
    assert_eq!(
        spec.table("t").unwrap().classified_by(9),
        ClassifiedBy::Nobody
    );
    assert!(spec.masks_anything());
}

/// The `ST` of `envelope_spec` in a group, and each column of table `t`
/// read from it, unmasked and under a mask that reduces dates to the year.
fn read_envelope(word: &str) -> Vec<(String, String, String)> {
    let spec = envelope_spec(word);
    let input =
        b"GS*HP*A*B*20240315*1230*7*X*005010~ST*TXT*0001*20240315*12*3.5*1230~SE*2*0001~GE*1*7~";
    let delimiters = Delimiters::new(b'*', b':', b'~');
    let document = Document::with_delimiters(&input[..], delimiters).unwrap();
    let mask = Mask::new(KEY, DateMode::Year).unwrap();
    let (plain, _) = Processor::run(&spec, &document, None);
    let (masked, _) = Processor::run(&spec, &document, Some(&mask));
    let (plain, masked) = (plain.get("t").unwrap(), masked.get("t").unwrap());
    let cell = |table: &Table, name: &str| table.column(name).unwrap().render(0).unwrap();
    COLUMNS
        .iter()
        .map(|&name| (name.to_string(), cell(plain, name), cell(masked, name)))
        .collect()
}

const KEY: &[u8] = b"oxedi-test-key-0";

#[test]
fn an_unclassified_column_is_masked_by_its_type() {
    let mask = Mask::new(KEY, DateMode::Year).unwrap();
    let token = String::from_utf8(mask.text(Phi::Id, b"TXT").to_vec()).unwrap();
    let index = read_envelope("")[6].1.clone();
    let expected = [
        ("a_text", "TXT", token.as_str()),
        ("b_control", "0001", "0001"),
        ("c_date", "2024-03-15", "2024-01-01"),
        ("d_integer", "12", "∅"),
        ("e_decimal", "3.50", "∅"),
        ("f_time", "12:30:00", "∅"),
        ("g_index", index.as_str(), index.as_str()),
    ];
    let expected = expected.map(|(name, read, masked)| (name.into(), read.into(), masked.into()));
    assert_eq!(read_envelope(""), expected);
}

#[test]
fn an_unclassified_column_reads_as_before_without_a_mask() {
    let unclassified = read_envelope("");
    let clear = read_envelope("clear");
    let as_read = |rows: &[(String, String, String)]| -> Vec<(String, String)> {
        rows.iter()
            .map(|(name, read, _)| (name.clone(), read.clone()))
            .collect()
    };
    assert_eq!(as_read(&unclassified), as_read(&clear));
    assert!(clear.iter().all(|(_, read, masked)| read == masked));
}

#[test]
fn a_spec_with_partial_flags_masks_the_rest() {
    // `c` flagged `name`; `d` reads the same text and `e` a date, both with no word.
    let columns = r#"{"segment":"AA","element":1,"phi":"name"},
        "d":{"segment":"AA","element":1},"e":{"segment":"AA","element":2}"#;
    let spec = single_column(columns, "").unwrap();
    let delimiters = Delimiters::new(b'*', b':', b'~');
    let document = Document::with_delimiters(&b"AA*SMITH*20240315~"[..], delimiters).unwrap();
    let mask = Mask::new(KEY, DateMode::Year).unwrap();
    let (tables, _) = Processor::run(&spec, &document, Some(&mask));
    let table = tables.get("t").unwrap();
    let row = ["c", "d", "e"].map(|name| table.column(name).unwrap().render(0).unwrap());
    let token = |kind| String::from_utf8(mask.text(kind, b"SMITH").to_vec()).unwrap();
    assert_eq!(row, [token(Phi::Name), token(Phi::Id), "2024-01-01".into()]);
}

#[test]
fn no_built_in_declared_column_is_classified_by_nobody() {
    for builtin in Builtin::all() {
        for table in builtin.spec.tables() {
            for (index, (column, _)) in table.columns.iter().enumerate() {
                let by = table.classified_by(index);
                let at = format!("{} {}.{column}", builtin.transaction.as_str(), table.name);
                assert_ne!(by, ClassifiedBy::Nobody, "{at}");
            }
        }
    }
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
