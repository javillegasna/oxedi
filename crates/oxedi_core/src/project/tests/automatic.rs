//! The automatic tables a projector fills when asked for every table.

use super::*;
use crate::mask::Mask;
use crate::spec::{NamedTablesError, TableSet};
use crate::spec_load::derivation;
use crate::vocabulary::{DateMode, Phi};

const INPUT: &str =
    "HD*B1~CL*C1*1~AJ*CO*45*10~LN*L1~AJ*PR*1*2~LN*L2~CL*C2*2~LN*L3~AJ*OA*3*4*5*6~TR~";

/// The tables `projector` fills from [`INPUT`].
fn fill(spec: &Spec, mut projector: Projector<'_>) -> Tables {
    stream(&mut LoopEngine::new(spec), &mut projector, INPUT)
}

fn names(tables: &Tables) -> Vec<&str> {
    tables.iter().map(|table| table.name()).collect()
}

/// The cells of column `column` of table `table`, rendered.
fn column(tables: &Tables, table: &str, column: &str) -> Vec<String> {
    let table = tables.get(table).unwrap();
    let (_, data) = table
        .columns()
        .iter()
        .find(|(name, _)| name == column)
        .unwrap();
    (0..table.len())
        .map(|row| data.render(row).unwrap())
        .collect()
}

#[test]
fn a_projector_fills_the_automatic_tables_only_when_asked() {
    let spec = spec();
    let declared = fill(&spec, Projector::new(&spec, &delimiters()));
    assert_eq!(
        names(&declared),
        ["adjustments", "claims", "heads", "lines", "edges"]
    );
    assert!(spec.every.get().is_none());
    let projector = Projector::with_set(&spec, &delimiters(), TableSet::All, derivation()).unwrap();
    let tables = fill(&spec, projector);
    assert_eq!(
        names(&tables),
        [
            "adjustments",
            "claims",
            "heads",
            "lines",
            "edges",
            "claim",
            "claim_aj",
            "claim_dt",
            "claim_rf",
            "head",
            "head_zz",
            "line",
            "line_aj",
            "line_dt",
            "note"
        ]
    );
    assert_eq!(
        column(&tables, "claim", "cl_cl01"),
        column(&tables, "claims", "claim_id")
    );
    assert_eq!(
        column(&tables, "claim", "cl_cl02"),
        column(&tables, "claims", "charge")
    );
    for shared in ["row", "segment"] {
        assert_eq!(
            column(&tables, "claim", shared),
            column(&tables, "claims", shared)
        );
    }
    assert_eq!(
        column(&tables, "line", "claim"),
        column(&tables, "lines", "claim")
    );
    assert_eq!(tables.get("note").unwrap().len(), 0);
}

#[test]
fn a_segment_that_repeats_fills_its_own_table() {
    let spec = spec();
    let projector = Projector::with_set(&spec, &delimiters(), TableSet::All, derivation()).unwrap();
    let tables = fill(&spec, projector);
    assert_eq!(
        rows(&tables, "claim_aj"),
        [
            "row | segment | head | claim | aj01 | aj02 | aj03 | aj04 | aj05",
            "1 | 2 | 1 | 1 | CO | 45 | 10.00 | ∅ | ∅",
        ]
    );
    assert_eq!(
        rows(&tables, "line_aj"),
        [
            "row | segment | head | claim | line | aj01 | aj02 | aj03 | aj04 | aj05",
            "1 | 4 | 1 | 1 | 1 | PR | 1 | 2.00 | ∅ | ∅",
            "2 | 8 | 1 | 2 | 3 | OA | 3 | 4.00 | 5 | 6.00",
        ]
    );
}

#[test]
fn a_named_automatic_table_is_filled_alone() {
    let spec = spec();
    let all = fill(
        &spec,
        Projector::with_set(&spec, &delimiters(), TableSet::All, derivation()).unwrap(),
    );
    let alone = fill(
        &spec,
        Projector::with_tables(&spec, &delimiters(), &["line"], derivation()).unwrap(),
    );
    assert_eq!(names(&alone), ["line"]);
    assert_eq!(rows(&alone, "line"), rows(&all, "line"));
    let Err(NamedTablesError::Unknown(unknown)) =
        Projector::with_tables(&spec, &delimiters(), &["nope"], derivation())
    else {
        panic!("an unknown name is refused");
    };
    assert_eq!(unknown.tables.last().map(String::as_str), Some("note"));
}

#[test]
fn a_masked_automatic_column_is_a_token_or_empty() {
    const KEY: &[u8] = b"oxedi-test-key-0";
    let spec = spec();
    let mask = Mask::new(KEY, DateMode::Year).unwrap();
    let all = || Projector::with_set(&spec, &delimiters(), TableSet::All, derivation()).unwrap();
    let plain = fill(&spec, all());
    let masked = fill(&spec, all().with_mask(&mask));
    let token = |value: &[u8]| String::from_utf8(mask.text(Phi::Id, value).to_vec()).unwrap();
    assert_eq!(
        column(&masked, "claim", "cl_cl01"),
        [token(b"C1"), token(b"C2")]
    );
    assert_eq!(column(&masked, "claim", "cl_cl02"), ["∅", "∅"]);
    for shared in ["row", "segment", "head"] {
        assert_eq!(
            column(&masked, "claim", shared),
            column(&plain, "claim", shared)
        );
    }
    // A declared column nobody classified is masked by its type.
    let claims_id = column(&masked, "claims", "claim_id");
    assert_eq!(claims_id, [token(b"C1"), token(b"C2")]);
    assert_eq!(column(&masked, "claims", "charge"), ["∅", "∅"]);
    assert_eq!(
        column(&masked, "line_aj", "aj01"),
        [token(b"PR"), token(b"OA")]
    );
    assert_eq!(column(&masked, "line_aj", "aj03"), ["∅", "∅"]);
    for shared in ["row", "segment", "claim", "line"] {
        assert_eq!(
            column(&masked, "line_aj", shared),
            column(&plain, "line_aj", shared)
        );
    }
}

#[test]
fn a_masked_automatic_number_or_time_is_empty() {
    // A line holds one `DT`, so its time is a column of the `line` table.
    let one_date = r#""ln":{"segment":"LN","pos":0},"dt":{"segment":"DT","pos":1,"max":1}"#;
    let json = SPEC.replace(
        r#""ln":{"segment":"LN","pos":0},"dt":{"segment":"DT","pos":1}"#,
        one_date,
    );
    let spec = Spec::from_json(&json).unwrap();
    let mask = Mask::new(b"oxedi-test-key-0", DateMode::Year).unwrap();
    let all = || Projector::with_set(&spec, &delimiters(), TableSet::All, derivation()).unwrap();
    let input = "HD*B1~CL*C1*12.5*3~LN*L1~DT*472*20240107*1230~TR~";
    let read = |mut projector: Projector<'_>| {
        let tables = stream(&mut LoopEngine::new(&spec), &mut projector, input);
        let at = |table: &str, name: &str| column(&tables, table, name);
        [
            at("claim", "cl_cl02"),
            at("claim", "cl_cl03"),
            at("line", "dt_dt03"),
        ]
    };
    assert_eq!(read(all()), [["12.50"], ["3"], ["12:30:00"]]);
    assert_eq!(read(all().with_mask(&mask)), [["∅"], ["∅"], ["∅"]]);
}
