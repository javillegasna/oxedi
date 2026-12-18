//! How the declared columns of a spec read each place a datum can sit at.

use crate::spec::{DatumPlaces, PlaceRead, Spec};
use crate::vocabulary::Phi;

#[test]
fn places_of_the_835() {
    let spec = Spec::builtin_835();
    let places = DatumPlaces::new(&spec);
    let cases: [(&[u8], usize, Option<PlaceRead>); 12] = [
        (b"N1", 2, Some(PlaceRead::Clear)),
        (b"NM1", 3, Some(PlaceRead::Kind(Phi::Name))),
        (b"CLP", 3, Some(PlaceRead::Clear)),
        (b"AMT", 2, Some(PlaceRead::Partial)),
        (b"DTM", 2, Some(PlaceRead::Kind(Phi::Date))),
        (b"TRN", 2, Some(PlaceRead::Kind(Phi::Id))),
        (b"ST", 2, Some(PlaceRead::Clear)),
        (b"SE", 1, Some(PlaceRead::Clear)),
        (b"BPR", 17, None),
        // Read clear in some occurrences of the id only.
        (b"NM1", 2, Some(PlaceRead::Partial)),
        (b"NM1", 8, Some(PlaceRead::Partial)),
        (b"PER", 3, Some(PlaceRead::Partial)),
    ];
    for (id, element, read) in cases {
        let at = String::from_utf8_lossy(id);
        assert_eq!(places.read((id, element, None)), read, "{at}{element:02}");
    }
}

/// `AM` occurrences of loop `A`: one taking `X` alone, one taking `Y` or `Z`,
/// one with no qualifier.
const ONE: &str = r#","one":{"segment":"AM","pos":1,"qualifier":{"element":1,"codes":["X"]}}"#;
const TWO: &str = r#","two":{"segment":"AM","pos":1,"qualifier":{"element":1,"codes":["Y","Z"]}}"#;
const PLAIN: &str = r#","am":{"segment":"AM","pos":1}"#;
/// A second loop that holds `AM` too.
const B: &str = r#","B":{"parent":"ST","trigger":{"segment":"BB"},"occurrences":{
    "bb":{"segment":"BB","pos":0},"am":{"segment":"AM","pos":1}}}"#;
/// A second loop that ends on `AM`.
const END: &str = r#","C":{"parent":"ST","trigger":{"segment":"CC"},"end":"AM"}"#;

/// A spec with an envelope and loop `A`, whose `AM` occurrences are `am`;
/// `more` adds loops, and `columns` are those of a table on `A`.
fn small(am: &str, more: &str, columns: &str) -> Spec {
    let tables = match columns {
        "" => String::new(),
        _ => format!(r#","tables":{{"t":{{"loops":["A"],"columns":{{{columns}}}}}}}"#),
    };
    Spec::from_json(&format!(
        r#"{{"name":"t","loops":{{
            "ST":{{"trigger":{{"segment":"ST"}},"end":"SE","control":{{"opener_element":2,"closer_element":2,"count_element":1,"count":"segments"}}}},
            "A":{{"parent":"ST","trigger":{{"segment":"AA"}},"occurrences":{{
                "aa":{{"segment":"AA","pos":0}}{am}}}}}{more}}},
            "segments":{{"AM":{{"elements":{{
                "1":{{"name":"code","type":"ID"}},"2":{{"name":"value","type":"AN"}}}}}}}}{tables}}}"#
    ))
    .unwrap()
}

/// How `AM02` is read in each case of `(occurrences of A, further loops,
/// columns)`.
fn assert_value_reads(cases: &[(&str, &str, &str, PlaceRead)]) {
    for &(am, more, columns, read) in cases {
        let spec = small(am, more, columns);
        let places = DatumPlaces::new(&spec);
        assert_eq!(
            places.read((&b"AM"[..], 2, None)),
            Some(read),
            "{am} {more} {columns}"
        );
    }
}

/// A column that reads `AM02` clear with no condition.
const CLEAR: &str = r#"{"segment":"AM","element":2,"phi":"clear"}"#;

#[test]
fn a_clear_column_under_a_condition_does_not_clear_its_place() {
    let two = format!("{ONE}{TWO}");
    assert_value_reads(&[
        (
            &two,
            "",
            r#""a":{"segment":"AM","where":{"1":"Y"},"element":2,"phi":"clear"}"#,
            PlaceRead::Partial,
        ),
        (
            &two,
            "",
            r#""a":{"occurrence":"two","element":2,"phi":"clear"}"#,
            PlaceRead::Partial,
        ),
        (&two, "", &format!(r#""a":{CLEAR}"#), PlaceRead::Clear),
    ]);
}

#[test]
fn a_qualified_reading_leaves_unread_a_segment_no_occurrence_takes() {
    let x = r#""a":{"segment":"AM","where":{"1":"X"},"element":2,"phi":"clear"}"#;
    let named = r#""a":{"occurrence":"one","element":2,"phi":"clear"}"#;
    let two = format!("{ONE}{TWO}");
    assert_value_reads(&[
        (ONE, "", x, PlaceRead::Partial),
        (ONE, "", named, PlaceRead::Partial),
        (ONE, "", &format!(r#""a":{CLEAR}"#), PlaceRead::Clear),
        (&two, "", x, PlaceRead::Partial),
        (&two, "", named, PlaceRead::Partial),
    ]);
}

#[test]
fn a_column_clears_its_place_only_in_the_loops_it_reads() {
    let column = format!(r#""a":{CLEAR}"#);
    assert_value_reads(&[
        (PLAIN, "", &column, PlaceRead::Clear),
        (PLAIN, B, &column, PlaceRead::Partial),
        (PLAIN, END, &column, PlaceRead::Partial),
    ]);
}

#[test]
fn a_kind_wins_over_clear_at_the_same_place() {
    let id = r#"{"segment":"AM","where":{"1":"Y"},"element":2,"phi":"id"}"#;
    let two = format!("{ONE}{TWO}");
    let kind = PlaceRead::Kind(Phi::Id);
    assert_value_reads(&[
        (&two, "", &format!(r#""a":{CLEAR},"b":{id}"#), kind),
        (&two, "", &format!(r#""a":{id},"b":{CLEAR}"#), kind),
    ]);
}

#[test]
fn a_spec_without_tables_has_no_clear_place() {
    let spec = small(ONE, "", "");
    let places = DatumPlaces::new(&spec);
    assert_eq!(places.read((&b"ST"[..], 2, None)), None);
    assert_eq!(places.read((&b"AM"[..], 2, None)), None);
    let id_only = small(ONE, "", r#""a":{"segment":"AM","element":2,"phi":"id"}"#);
    assert_eq!(DatumPlaces::new(&id_only).read((&b"ST"[..], 2, None)), None);
}
