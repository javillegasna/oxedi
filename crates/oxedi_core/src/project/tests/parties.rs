//! The `parties` table: one row per segment an occurrence marked as a party
//! captures.

use super::{delimiters, rows, stream};
use crate::engine::LoopEngine;
use crate::mask::Mask;
use crate::project::Projector;
use crate::spec::{PartyColumn, Spec, TableSet};
use crate::spec_load::derivation;
use crate::vocabulary::DateMode;

/// The segment and the block every spec of these tests shares.
const PARTY: &str = r#""segments":{"NM1":{"elements":{"1":{"name":"entity","type":"ID"}}}},
    "blocks":{"party":{"forms":{"NM1":{"entity_code":"1"}},"roles":{"QC":{"name":"patient"}}}}}"#;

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

/// A root loop that opens on a marked `NM1`.
fn root() -> Spec {
    let loops = r#"{"name":"t","loops":{"r":{"trigger":{"segment":"NM1"},
        "occurrences":{"name":{"segment":"NM1","pos":1,"block":"party"}}}},"#;
    Spec::from_json(&format!("{loops}{PARTY}")).unwrap()
}

const NESTED: &str = "HDR~NM1*PR~NM1*PR~CLM~NM1*QC~NM1*82~";

const PATIENT: &str = "c | 1 | patient_name | c | 1 | QC | patient";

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
    let b = [1, 2].map(|row| format!("b | {row} | payer_name | a | 1 | PR | ∅"));
    assert_eq!(parties_of(&nested(), NESTED, "b"), b);
}

#[test]
fn a_party_inside_a_loop_belongs_to_that_loop() {
    let c = [PATIENT, "c | 1 | provider_name | c | 1 | 82 | ∅"];
    assert_eq!(parties_of(&nested(), NESTED, "c"), c);
}

#[test]
fn a_root_party_has_no_loop_above() {
    let r = ["r | 1 | name | ∅ | ∅ | QC | patient"];
    assert_eq!(parties_of(&root(), "NM1*QC~", "r"), r);
}

#[test]
fn a_party_without_an_entity_code_has_no_code_and_no_role() {
    let r = [1, 2].map(|row| format!("r | {row} | name | ∅ | ∅ | ∅ | ∅"));
    assert_eq!(parties_of(&root(), "NM1*~NM1~", "r"), r);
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
