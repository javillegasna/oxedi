//! The `parties` and `party_ids` tables: one row per segment an occurrence
//! marked as a party captures, and per such segment that holds an id.

use super::{delimiters, rows, stream};
use crate::engine::LoopEngine;
use crate::mask::Mask;
use crate::project::Projector;
use crate::spec::{PARTY_ID_COLUMNS, PartyColumn, Spec, TableSet};
use crate::spec_load::derivation;
use crate::tokenizer::Tokenizer;
use crate::vocabulary::{DateMode, Phi};

/// The segments and the block every spec of these tests shares: `NM1` and
/// `N1` place the concepts apart, and the block names a patient and a
/// provider role, a patient and a provider id kind each, and `REF` as its
/// ids segment.
const PARTY: &str = r#""segments":{
    "NM1":{"elements":{"1":{"name":"entity","type":"ID"},"3":{"name":"last","type":"AN"},
        "4":{"name":"first","type":"AN"},"8":{"name":"qualifier","type":"ID"},"9":{"name":"id","type":"AN"}}},
    "N1":{"elements":{"1":{"name":"entity","type":"ID"},"2":{"name":"name","type":"AN"},
        "3":{"name":"qualifier","type":"ID"},"4":{"name":"id","type":"AN"}}},
    "REF":{"elements":{"1":{"name":"qualifier","type":"ID"},"2":{"name":"id","type":"AN"}}}},
    "blocks":{"party":{"forms":{
        "NM1":{"entity_code":"1","name":"3","first_name":"4","id_qualifier":"8","id":"9"},
        "N1":{"entity_code":"1","name":"2","id_qualifier":"3","id":"4"}},
    "ids":{"segment":"REF","qualifier":"1","value":"2"},
    "roles":{"QC":{"name":"patient","patient":true},"85":{"name":"billing_provider"}},
    "id_kinds":{"MI":{"name":"member_id","patient":true},"XX":{"name":"npi"},
        "EI":{"name":"tax_id"},"SY":{"name":"ssn","patient":true}}}}}"#;

/// The five name and id cells of a party that holds none.
const NO_NAME: &str = " | ∅ | ∅ | ∅ | ∅ | ∅";

/// `a` on `HDR`; under it `b`, opening on a marked `NM1`, holding a `REF`
/// and a child `d` on `LX` that holds one too, and `c`, opening on `CLM`,
/// holding two marked `NM1` told apart by their qualifier and a `REF`.
fn nested() -> Spec {
    let loops = r#"{"name":"t","loops":{
        "a":{"trigger":{"segment":"HDR"}},
        "b":{"parent":"a","trigger":{"segment":"NM1","where":{"1":"PR"}},"occurrences":{
            "payer_name":{"segment":"NM1","pos":1,"block":"party"},"payer_ref":{"segment":"REF","pos":2},
            "payer_contact":{"segment":"PER","pos":3}}},
        "d":{"parent":"b","trigger":{"segment":"LX"},"occurrences":{
            "line":{"segment":"LX","pos":1},"line_ref":{"segment":"REF","pos":2}}},
        "c":{"parent":"a","trigger":{"segment":"CLM"},"occurrences":{
            "claim":{"segment":"CLM","pos":1},
            "patient_name":{"segment":"NM1","pos":2,"block":"party","qualifier":{"element":1,"codes":["QC"]}},
            "provider_name":{"segment":"NM1","pos":2,"block":"party","qualifier":{"element":1,"codes":["82"]}},
            "claim_ref":{"segment":"REF","pos":3}}}
    },"#;
    Spec::from_json(&format!("{loops}{PARTY}")).unwrap()
}

/// A root loop that opens on a marked `NM1` and holds a marked `N1` and a
/// `REF`.
fn root() -> Spec {
    root_with("", PARTY)
}

/// [`root`] with `tables`, a `"tables"` entry and its comma, or nothing, and
/// `party` in place of [`PARTY`].
fn root_with(tables: &str, party: &str) -> Spec {
    let loops = r#"{"name":"t","loops":{"r":{"trigger":{"segment":"NM1"},"occurrences":{
        "name":{"segment":"NM1","pos":1,"block":"party"},
        "place":{"segment":"N1","pos":2,"block":"party"},"name_ref":{"segment":"REF","pos":3}}}},"#;
    Spec::from_json(&format!("{loops}{tables}{party}")).unwrap()
}

const NESTED: &str = "HDR~NM1*PR~NM1*PR~CLM~NM1*QC~NM1*82~";

const PATIENT: &str = "c | 1 | patient_name | c | 1 | QC | patient | ∅ | ∅ | ∅ | ∅ | ∅";

fn all(spec: &Spec) -> Projector<'_> {
    Projector::with_set(spec, &delimiters(), TableSet::All, derivation()).unwrap()
}

/// The rows of the `parties` table `projector` fills from `input`, header first.
fn parties(spec: &Spec, projector: Projector<'_>, input: &str) -> Vec<String> {
    read(spec, projector, input, "parties")
}

/// The rows of table `table` `projector` fills from `input`, header first.
fn read(spec: &Spec, mut projector: Projector<'_>, input: &str, table: &str) -> Vec<String> {
    let tables = stream(&mut LoopEngine::new(spec), &mut projector, input);
    rows(&tables, table)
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

/// The rows of a `parties` table, header left out, each split into its cells.
fn split(rows: Vec<String>) -> Vec<Vec<String>> {
    let split = |row: &String| row.split(" | ").map(str::to_string).collect();
    rows.iter().skip(1).map(split).collect()
}

/// The `parties` rows `spec` gives for `input` under the test key.
fn masked(spec: &Spec, input: &str) -> Vec<Vec<String>> {
    masked_in(spec, input.as_bytes(), "parties")
}

/// The rows of table `table` `spec` gives for `input` under the test key.
fn masked_in(spec: &Spec, input: &[u8], table: &str) -> Vec<Vec<String>> {
    let mask = Mask::new(b"oxedi-test-key-0", DateMode::Shift).unwrap();
    let mut projector = all(spec).with_mask(&mask);
    let tables = stream(&mut LoopEngine::new(spec), &mut projector, input);
    split(rows(&tables, table))
}

/// The token the test key gives `value` as `kind`, as a cell shows it.
fn token(kind: Phi, value: &str) -> String {
    let mask = Mask::new(b"oxedi-test-key-0", DateMode::Shift).unwrap();
    String::from_utf8(mask.text(kind, value.as_bytes()).to_vec()).unwrap()
}

/// Entity code, id qualifier, whether a mask hides the name, whether it
/// hides the id.
const MASK_CASES: [(&str, &str, bool, bool); 7] = [
    ("85", "XX", false, false),
    ("QC", "MI", true, true),
    ("85", "MI", false, true),
    ("QC", "XX", true, true),
    ("ZZ", "XX", true, true),
    ("85", "ZZ", false, true),
    ("85", "", false, true),
];

#[test]
fn a_mask_hides_a_party_by_its_role_and_id_kind() {
    for (code, qualifier, name, id) in MASK_CASES {
        let rows = masked(&root(), &format!("NM1*{code}*1*DOE*JO****{qualifier}*7~"));
        let values = [
            (name, Phi::Name, "DOE"),
            (name, Phi::Name, "JO"),
            (id, Phi::Id, "7"),
        ];
        let shown = values.map(|(hide, kind, value)| match hide {
            true => token(kind, value),
            false => value.to_string(),
        });
        let cells = [7, 8, 11].map(|at| rows[0][at].clone());
        assert_eq!(cells, shown, "{code} {qualifier}");
    }
}

#[test]
fn a_masked_name_is_the_token_any_table_gives_it() {
    let names = r#""tables":{"names":{"loops":["r"],"ref":"r","columns":{
        "last":{"occurrence":"name","element":3,"phi":"name"}}}},"#;
    let spec = root_with(names, PARTY);
    let mask = Mask::new(b"oxedi-test-key-0", DateMode::Shift).unwrap();
    let mut projector = all(&spec).with_mask(&mask);
    let tables = stream(&mut LoopEngine::new(&spec), &mut projector, "NM1*QC*1*DOE~");
    let doe = token(Phi::Name, "DOE");
    assert!(rows(&tables, "names")[1].ends_with(&format!(" | {doe}")));
    assert_eq!(masked(&spec, "NM1*QC*1*DOE~")[0][7], doe);
}

#[test]
fn an_empty_name_stays_null_under_a_mask() {
    let rows = masked(&root(), "NM1*QC*1~N1*QC**MI~");
    for row in rows {
        assert_eq!([&row[7], &row[8], &row[11]], ["∅"; 3]);
    }
}

#[test]
fn a_mask_never_hides_the_codes() {
    let input = "NM1*QC*1*DOE*JO****MI*7~N1*ZZ*HOME*SY*8~NM1*85*2*CLINIC*****XX*9~";
    let spec = root();
    let codes = |rows: Vec<Vec<String>>| -> Vec<_> {
        let codes = |row: &Vec<String>| [0, 1, 2, 3, 4, 5, 6, 9, 10].map(|at| row[at].clone());
        rows.iter().map(codes).collect()
    };
    let plain = codes(split(parties(&spec, all(&spec), input)));
    assert_eq!(plain.len(), 3);
    assert_eq!(codes(masked(&spec, input)), plain);
}

#[test]
fn a_party_with_an_id_has_a_row_in_party_ids() {
    let spec = root();
    let input = "NM1*85*2*CLINIC*****XX*123~";
    let rows = read(&spec, all(&spec), input, "party_ids");
    let header = PARTY_ID_COLUMNS.map(PartyColumn::name).join(" | ");
    assert_eq!(rows, [header, "r | 1 | name | XX | npi | 123".into()]);
}

#[test]
fn a_party_without_an_id_has_no_row_in_party_ids() {
    let spec = root();
    let input = "NM1*85*2*CLINIC~N1*85*HOME*XX~NM1*QC*1*DOE*JO****MI~";
    assert_eq!(read(&spec, all(&spec), input, "party_ids").len(), 1);
}

#[test]
fn every_party_id_matches_its_party() {
    let input = "NM1*QC*1*DOE*JO****MI*7~N1*ZZ*HOME*SY*8~NM1*85*2*CLINIC*****XX*9~\
        NM1*85*2*X~N1*85*Y**5~";
    let spec = root();
    for mask in [false, true] {
        let rows = |table| match mask {
            true => masked_in(&spec, input.as_bytes(), table),
            false => split(read(&spec, all(&spec), input, table)),
        };
        let (parties, ids) = (rows("parties"), rows("party_ids"));
        let with_id = parties.iter().filter(|party| party[11] != "∅").count();
        assert_eq!((ids.len(), with_id), (4, 4), "mask {mask}");
        for id in &ids {
            let same = |party: &&Vec<String>| party[..3] == id[..3];
            let party: Vec<_> = parties.iter().filter(same).collect();
            assert_eq!(party.len(), 1, "{id:?}");
            assert_eq!(party[0][9..], id[3..], "mask {mask}");
        }
    }
}

#[test]
fn party_ids_alone_fills_no_parties() {
    let spec = root();
    let input = "NM1*85*2*CLINIC*****XX*9~N1*QC*HOME*MI*8~";
    for name in ["party_ids", "parties"] {
        let mut alone =
            Projector::with_tables(&spec, &delimiters(), &[name], derivation()).unwrap();
        let plans = alone.parties.as_ref().unwrap();
        let filled = (plans.parties.is_some(), plans.ids.is_some());
        assert_eq!(filled, (name == "parties", name == "party_ids"));
        assert_eq!(plans.ids_segment.is_some(), name == "party_ids");
        let tables = stream(&mut LoopEngine::new(&spec), &mut alone, input);
        let names: Vec<&str> = tables.iter().map(|table| table.name()).collect();
        assert_eq!(names, [name]);
        assert_eq!(rows(&tables, name), read(&spec, all(&spec), input, name));
    }
}

#[test]
fn a_mask_hides_a_party_id_by_role_and_kind() {
    // The block without its roles and id kinds.
    let cut = PARTY[..PARTY.find(r#""roles""#).unwrap()].trim_end();
    let bare = format!("{}}}}}}}", cut.trim_end_matches(','));
    let case = |code: &str, qualifier: &str| format!("NM1*{code}*1*DOE*JO****{qualifier}*7~");
    let mut cases: Vec<(Spec, Vec<u8>, bool)> = (MASK_CASES.iter())
        .map(|&(code, qualifier, _, id)| (root(), case(code, qualifier).into_bytes(), id))
        .collect();
    cases.extend([
        (root(), case("", "XX").into_bytes(), true),
        (root_with("", &bare), case("85", "XX").into_bytes(), true),
        (root(), b"NM1*\xff*1*DOE*JO****XX*7~".to_vec(), true),
        (root(), b"NM1*85*1*DOE*JO****\xff*7~".to_vec(), true),
    ]);
    for (spec, input, hide) in cases {
        let id = masked_in(&spec, &input, "party_ids")[0][5].clone();
        let shown = (id == token(Phi::Id, "7"), id == "7");
        assert_eq!(shown, (hide, !hide), "{}", String::from_utf8_lossy(&input));
    }
}

/// The rows of the `party_ids` table `spec` gives for `input`, header left out.
fn ids_of(spec: &Spec, input: &str) -> Vec<String> {
    read(spec, all(spec), input, "party_ids").split_off(1)
}

#[test]
fn an_ids_segment_of_the_loop_a_party_opens_is_its_id() {
    let rows = ids_of(&nested(), "HDR~NM1*PR*2*CLINIC*****XX*123~REF*EI*999~");
    let b = ["XX | npi | 123", "EI | tax_id | 999"].map(|id| format!("b | 1 | payer_name | {id}"));
    assert_eq!(rows, b);
}

#[test]
fn a_qualifier_that_is_no_id_kind_is_not_an_id() {
    assert_eq!(ids_of(&nested(), "HDR~NM1*PR~REF*G1*555~"), [""; 0]);
}

#[test]
fn an_ids_segment_in_a_loop_no_party_opens_is_not_an_id() {
    assert_eq!(ids_of(&nested(), "HDR~CLM~NM1*QC~REF*EI*1~"), [""; 0]);
}

#[test]
fn an_ids_segment_of_a_child_loop_is_not_the_partys() {
    assert_eq!(ids_of(&nested(), "HDR~NM1*PR~LX~REF*EI*1~"), [""; 0]);
}

#[test]
fn an_ids_segment_after_a_child_loop_closes_is_the_partys() {
    let rows = ids_of(&nested(), "HDR~NM1*PR~LX~REF*EI*1~PER~REF*EI*2~");
    assert_eq!(rows, ["b | 1 | payer_name | EI | tax_id | 2"]);
}

#[test]
fn each_instance_gives_its_ids_to_its_own_party() {
    let rows = ids_of(&nested(), "HDR~NM1*PR~REF*EI*1~NM1*PR~REF*EI*2~");
    let b = [1, 2].map(|row| format!("b | {row} | payer_name | EI | tax_id | {row}"));
    assert_eq!(rows, b);
}

#[test]
fn an_ids_segment_without_a_value_is_not_an_id() {
    assert_eq!(ids_of(&nested(), "HDR~NM1*PR~REF*EI~REF*EI*~"), [""; 0]);
}

#[test]
fn a_block_without_ids_lists_only_the_segments_own_id() {
    let ids = r#""ids":{"segment":"REF","qualifier":"1","value":"2"},"#;
    let party = PARTY.replace(ids, "");
    assert_ne!(party, PARTY);
    let input = "NM1*85*2*CLINIC*****XX*123~REF*EI*999~";
    let rows = ids_of(&root_with("", &party), input);
    assert_eq!(rows, ["r | 1 | name | XX | npi | 123"]);
}

#[test]
fn a_mask_hides_an_ids_segment_by_party_and_kind() {
    // Entity code, id qualifier, whether a mask hides the id.
    let cases = [
        ("85", "EI", false),
        ("85", "SY", true),
        ("QC", "EI", true),
        ("ZZ", "EI", true),
        ("", "EI", true),
    ];
    for (code, qualifier, hide) in cases {
        let input = format!("NM1*{code}*1*DOE~REF*{qualifier}*7~");
        let rows = masked_in(&root(), input.as_bytes(), "party_ids");
        let shown = (rows[0][5] == token(Phi::Id, "7"), rows[0][5] == "7");
        assert_eq!((rows.len(), shown), (1, (hide, !hide)), "{input}");
    }
}

#[test]
fn a_reading_in_batches_lists_each_id_once() {
    let spec = nested();
    let input = "HDR~NM1*PR*2*X*****XX*1~REF*EI*2~LX~REF*EI*3~NM1*PR~REF*SY*4~CLM~REF*EI*5~";
    let (mut engine, mut projector) = (LoopEngine::new(&spec), all(&spec));
    let mut batched = Vec::new();
    for segment in Tokenizer::with_delimiters(input.as_bytes(), delimiters()) {
        let events = engine.feed(&segment).to_vec();
        projector.on(&segment, &events, engine.path());
        batched.extend(rows(&projector.take_tables(), "party_ids").split_off(1));
    }
    projector.finish(engine.finish());
    batched.extend(rows(&projector.take_tables(), "party_ids").split_off(1));
    assert_eq!((batched.len(), batched), (3, ids_of(&spec, input)));
}

#[test]
fn a_masked_party_ids_alone_equals_its_rows_among_every_table() {
    let spec = root();
    let input = "NM1*QC*1*DOE*****MI*7~REF*EI*8~NM1*85*2*X*****XX*9~REF*SY*1~";
    let mask = Mask::new(b"oxedi-test-key-0", DateMode::Shift).unwrap();
    let alone = Projector::with_tables(&spec, &delimiters(), &["party_ids"], derivation());
    let mut alone = alone.unwrap().with_mask(&mask);
    let tables = stream(&mut LoopEngine::new(&spec), &mut alone, input);
    let rows = split(rows(&tables, "party_ids"));
    assert_eq!((rows.len(), &rows[1][5]), (4, &token(Phi::Id, "8")));
    assert_eq!(rows, masked_in(&spec, input.as_bytes(), "party_ids"));
}
