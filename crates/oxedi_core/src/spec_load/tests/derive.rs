//! The automatic tables a spec derives the first time every table is asked
//! for.

use crate::spec::test_support::{spec, two_parents};
use crate::spec::{AutomaticTablesError, ColumnSource, Spec, TableDef, TableKind, TableSet};
use crate::spec_load::{Builtin, Version};
use crate::vocabulary::{Phi, Pick};

/// The names, separated by spaces.
fn joined<'a>(names: impl Iterator<Item = &'a str>) -> String {
    names.collect::<Vec<_>>().join(" ")
}

fn names(tables: &[TableDef]) -> String {
    joined(tables.iter().map(|table| table.name.as_str()))
}

fn columns(table: &TableDef) -> String {
    joined(table.columns.iter().map(|(name, _)| name.as_str()))
}

fn automatic<'s>(spec: &'s Spec, name: &str) -> &'s TableDef {
    spec.table_in(TableSet::All, name).unwrap().unwrap()
}

/// The names of the tables above `name`, outermost first.
fn ancestors(spec: &Spec, name: &str) -> String {
    let all = spec.tables_of(TableSet::All).unwrap();
    joined(
        automatic(spec, name)
            .ancestors
            .iter()
            .map(|&above| all[above].name.as_str()),
    )
}

#[test]
fn each_loop_that_repeats_gets_an_automatic_table() {
    let spec = spec();
    assert_eq!(
        names(spec.automatic_tables().unwrap()),
        "claim head line note"
    );
    for table in spec.automatic_tables().unwrap() {
        assert_eq!(table.kind, TableKind::Automatic);
        assert_eq!(table.reference, table.name);
    }
    assert_eq!(names(spec.tables()), "adjustments claims heads lines edges");
    assert_eq!(spec.tables_of(TableSet::All).unwrap().len(), 9);
}

#[test]
fn an_automatic_table_reads_each_element_of_its_occurrences() {
    let spec = spec();
    let claim = automatic(&spec, "claim");
    assert_eq!(
        columns(claim),
        "cl_cl01 cl_cl02 cl_cl03 cl_cl04_01 cl_cl04_02"
    );
    assert_eq!(
        claim.columns[0].1,
        ColumnSource::Element {
            loop_id: None,
            segment: b"CL".to_vec(),
            conditions: vec![],
            occurrence: Some("cl".into()),
            pick: Pick::First,
            element: 1,
            component: None,
        }
    );
    assert_eq!(columns(automatic(&spec, "head")), "hd_hd01");
    assert!(automatic(&spec, "note").columns.is_empty());
    assert_eq!(ancestors(&spec, "claim"), "head");
    assert_eq!(ancestors(&spec, "line"), "head claim");
}

#[test]
fn an_automatic_table_skips_occurrences_that_repeat() {
    let spec = spec();
    let claim = automatic(&spec, "claim");
    let repeated = (claim.columns.iter())
        .find(|(name, _)| ["dt_", "aj_", "rf_"].iter().any(|p| name.starts_with(p)));
    assert_eq!(repeated, None);
}

#[test]
fn a_claim_under_two_parents_refers_to_both_levels_above() {
    let spec = two_parents();
    assert_eq!(
        names(spec.automatic_tables().unwrap()),
        "a b c claim line top"
    );
    assert_eq!(ancestors(&spec, "claim"), "top a b c");
    assert_eq!(ancestors(&spec, "line"), "top a b c claim");
}

#[test]
fn automatic_columns_are_flagged_for_the_mask() {
    let spec = spec();
    let claim = automatic(&spec, "claim");
    assert_eq!(claim.phi(0), Some(Phi::Id));
    assert_eq!(claim.phi(1), Some(Phi::Id));
    assert!(!spec.masks_anything());
    let remittance = &Builtin::find("835", Version::V5010).unwrap().spec;
    assert!(remittance.masks_anything());
}

#[test]
fn the_automatic_tables_are_derived_when_first_asked_for() {
    let spec = spec();
    assert!(spec.every.get().is_none());
    assert_eq!(spec.tables().len(), 5);
    assert!(spec.every.get().is_none());
    assert_eq!(spec.automatic_tables().unwrap().len(), 4);
    assert!(spec.every.get().is_some());
}

#[test]
fn a_column_named_like_a_reference_above_is_refused_when_asked_for() {
    let json = r#"{"name":"t","loops":{
        "c_cc01":{"trigger":{"segment":"ST"}},
        "c":{"parent":"c_cc01","trigger":{"segment":"CC"},"occurrences":{"c":{"segment":"CC","pos":1}}}
    },"segments":{"CC":{"elements":{"1":{"name":"a","type":"AN"}}}}}"#;
    let spec = Spec::from_json(json).unwrap();
    let refused = AutomaticTablesError::ReservedName {
        table: "c".into(),
        column: "c_cc01".into(),
    };
    assert_eq!(spec.tables_of(TableSet::All), Err(refused.clone()));
    assert_eq!(spec.automatic_tables(), Err(refused));
}
