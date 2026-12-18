//! The `parties` table: one row per segment an occurrence marked as a party
//! captures.

use super::{delimiters, rows, stream};
use crate::engine::LoopEngine;
use crate::mask::Mask;
use crate::project::Projector;
use crate::spec::{PartyColumn, Spec, TableSet};
use crate::spec_load::derivation;
use crate::vocabulary::DateMode;

/// The segments and the block every spec of these tests shares: `NM1` and
/// `N1` place the concepts apart, and the block names a patient and a
/// provider role and a patient and a provider id kind.
const PARTY: &str = r#""segments":{
    "NM1":{"elements":{"1":{"name":"entity","type":"ID"},"3":{"name":"last","type":"AN"},
        "4":{"name":"first","type":"AN"},"8":{"name":"qualifier","type":"ID"},"9":{"name":"id","type":"AN"}}},
    "N1":{"elements":{"1":{"name":"entity","type":"ID"},"2":{"name":"name","type":"AN"},
        "3":{"name":"qualifier","type":"ID"},"4":{"name":"id","type":"AN"}}}},
    "blocks":{"party":{"forms":{
        "NM1":{"entity_code":"1","name":"3","first_name":"4","id_qualifier":"8","id":"9"},
        "N1":{"entity_code":"1","name":"2","id_qualifier":"3","id":"4"}},
    "roles":{"QC":{"name":"patient","patient":true},"85":{"name":"billing_provider"}},
    "id_kinds":{"MI":{"name":"member_id","patient":true},"XX":{"name":"npi"}}}}}"#;

/// The five name and id cells of a party that holds none.
const NO_NAME: &str = " | ∅ | ∅ | ∅ | ∅ | ∅";

/// `a` on `HDR`; under it `b`, opening on a marked `NM1`, and `c`, opening on
/// `CLM` and holding two marked `NM1` told apart by their qualifier.
fn nested() -> Spec {
    let loops = r#"{"name":"t","loops":{
        "a":{"trigger":{"segment":"HDR"}},
        "b":{"parent":"a","trigger":{"segment":"NM1","where":{"1":"PR"}},
            "occurrences":{"payer_name":{"segment":"NM1","pos":1,"block":"party"}}},
        "c":{"parent":"a","trigger":{"segment":"CLM"},"occurrences":{
            "claim":{"segment":"CLM","pos":1},
            "patient_name":{"segment":"NM1","pos":2,"block":"party","qualifier":{"element":1,"codes":["QC"]}},
            "provider_name":{"segment":"NM1","pos":2,"block":"party","qualifier":{"element":1,"codes":["82"]}}}}
    },"#;
    Spec::from_json(&format!("{loops}{PARTY}")).unwrap()
}

/// A root loop that opens on a marked `NM1` and holds a marked `N1`.
fn root() -> Spec {
    root_with("")
}

/// [`root`] with `tables`, a `"tables"` entry and its comma, or nothing.
fn root_with(tables: &str) -> Spec {
    let loops = r#"{"name":"t","loops":{"r":{"trigger":{"segment":"NM1"},"occurrences":{
        "name":{"segment":"NM1","pos":1,"block":"party"},
        "place":{"segment":"N1","pos":2,"block":"party"}}}},"#;
    Spec::from_json(&format!("{loops}{tables}{PARTY}")).unwrap()
}

const NESTED: &str = "HDR~NM1*PR~NM1*PR~CLM~NM1*QC~NM1*82~";

const PATIENT: &str = "c | 1 | patient_name | c | 1 | QC | patient | ∅ | ∅ | ∅ | ∅ | ∅";

fn all(spec: &Spec) -> Projector<'_> {
    Projector::with_set(spec, &delimiters(), TableSet::All, derivation()).unwrap()
}

/// The rows of the `parties` table `projector` fills from `input`, header first.
fn parties(spec: &Spec, mut projector: Projector<'_>, input: &str) -> Vec<String> {
    let tables = stream(&mut LoopEngine::new(spec), &mut projector, input);
    rows(&tables, "parties")
}

/// The rows of the `parties` table whose `loop` is `name`.
fn parties_of(spec: &Spec, input: &str, name: &str) -> Vec<String> {
    let (prefix, mut rows) = (format!("{name} | "), parties(spec, all(spec), input));
    rows.retain(|row| row.starts_with(&prefix));
    rows
}

#[test]
fn a_party_that_opens_its_loop_belongs_to_the_loop_above() {
    let b = [1, 2].map(|row| format!("b | {row} | payer_name | a | 1 | PR | ∅{NO_NAME}"));
    assert_eq!(parties_of(&nested(), NESTED, "b"), b);
}

#[test]
fn a_party_inside_a_loop_belongs_to_that_loop() {
    let provider = format!("c | 1 | provider_name | c | 1 | 82 | ∅{NO_NAME}");
    let c = [PATIENT, &provider];
    assert_eq!(parties_of(&nested(), NESTED, "c"), c);
}

#[test]
fn a_root_party_has_no_loop_above() {
    let r = [format!("r | 1 | name | ∅ | ∅ | QC | patient{NO_NAME}")];
    assert_eq!(parties_of(&root(), "NM1*QC~", "r"), r);
}

#[test]
fn a_party_without_an_entity_code_has_no_code_and_no_role() {
    let r = [1, 2].map(|row| format!("r | {row} | name | ∅ | ∅ | ∅ | ∅{NO_NAME}"));
    assert_eq!(parties_of(&root(), "NM1*~NM1~", "r"), r);
}

#[test]
fn a_party_carries_its_name_and_id() {
    let r = ["r | 1 | name | ∅ | ∅ | 85 | billing_provider | CLINIC | ∅ | XX | npi | 123"];
    assert_eq!(parties_of(&root(), "NM1*85*2*CLINIC*****XX*123~", "r"), r);
}

#[test]
fn a_form_without_a_concept_gives_a_null_cell() {
    let rows = parties_of(&root(), "NM1*85~N1*QC*HOME*MI*M1~", "r");
    let n1 = "r | 1 | place | r | 1 | QC | patient | HOME | ∅ | MI | member_id | M1";
    assert_eq!(rows[1], n1);
}

#[test]
fn an_id_qualifier_the_block_does_not_name_has_no_kind() {
    let r = ["r | 1 | name | ∅ | ∅ | 85 | billing_provider | CLINIC | ∅ | ZZ | ∅ | 123"];
    assert_eq!(parties_of(&root(), "NM1*85*2*CLINIC*****ZZ*123~", "r"), r);
}

#[test]
fn parties_alone_equals_parties_among_every_table() {
    let spec = nested();
    let mut alone = Projector::with_tables(&spec, &delimiters(), &["parties"], derivation());
    let tables = stream(&mut LoopEngine::new(&spec), alone.as_mut().unwrap(), NESTED);
    let names: Vec<&str> = tables.iter().map(|table| table.name()).collect();
    assert_eq!(names, ["parties"]);
    let rows = rows(&tables, "parties");
    assert_eq!(rows[0], PartyColumn::ALL.map(PartyColumn::name).join(" | "));
    assert_eq!((rows.len(), rows), (5, parties(&spec, all(&spec), NESTED)));
}

#[test]
fn a_default_reading_builds_no_parties() {
    let spec = nested();
    let declared = Projector::with_set(&spec, &delimiters(), TableSet::Declared, derivation());
    let edges = Projector::with_tables(&spec, &delimiters(), &["edges"], derivation());
    let automatic = Projector::with_tables(&spec, &delimiters(), &["b"], derivation());
    for mut projector in [declared.unwrap(), edges.unwrap(), automatic.unwrap()] {
        assert!(projector.parties.is_none());
        let tables = stream(&mut LoopEngine::new(&spec), &mut projector, NESTED);
        assert!(tables.get("parties").is_none());
    }
}

#[test]
fn a_mask_leaves_the_parties_table_as_read() {
    let spec = nested();
    let mask = Mask::new(b"oxedi-test-key-0", DateMode::Shift).unwrap();
    let masked = parties(&spec, all(&spec).with_mask(&mask), NESTED);
    assert_eq!(masked, parties(&spec, all(&spec), NESTED));
    assert!(masked.iter().any(|row| row == PATIENT));
}
