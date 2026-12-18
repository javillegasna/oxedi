//! What the party block says of a column: clear, masked as a name or an id,
//! or nothing, by the role the matching of the occurrences it reads fixes.

use crate::delimiters::Delimiters;
use crate::document::Document;
use crate::mask::Mask;
use crate::process::Processor;
use crate::spec::*;
use crate::spec_load::*;
use crate::vocabulary::{DateMode, Phi};

/// `NM1` and the party block: a patient role `QC`, a provider role `85`, a
/// patient id kind `MI` and a provider id kind `XX`.
const PARTY: &str = r#""segments":{"NM1":{"elements":{"1":{"name":"entity","type":"ID"},
    "2":{"name":"type","type":"ID"},"3":{"name":"last","type":"AN"},"4":{"name":"first","type":"AN"},
    "8":{"name":"qualifier","type":"ID"},"9":{"name":"id","type":"AN"}}}},
    "blocks":{"party":{"forms":{"NM1":{"entity_code":"1","name":"3","first_name":"4","id_qualifier":"8","id":"9"}},
    "roles":{"QC":{"name":"patient","patient":true},"85":{"name":"billing_provider"}},
    "id_kinds":{"MI":{"name":"member_id","patient":true},"XX":{"name":"npi"}}}}"#;

/// What fixes the entity code of the `NM1` occurrence `n`, if anything.
#[derive(Debug, Clone, Copy)]
enum Roles {
    /// The occurrence's qualifier on the entity code.
    Qualifier(&'static [&'static str]),
    /// The loop's trigger (`NM102` `2`) opens on it; with `again` the loop holds
    /// [`M`], with `child` it has [`C`], which can open it without its trigger.
    Trigger {
        code: &'static str,
        again: bool,
        child: bool,
    },
    /// Nothing.
    Free,
}

/// A second `NM1` occurrence, told apart from `n` by `NM102`.
const M: &str = r#","m":{"segment":"NM1","pos":2,"qualifier":{"element":2,"codes":["1"]}}"#;

/// A child loop of `r` on `PER`, closing `r`'s object first.
const C: &str = r#"},"c":{"parent":"r","trigger":{"segment":"PER"},"occurrences":{"p":{"segment":"PER","pos":1}}"#;

fn quoted(codes: &[&str]) -> String {
    let codes: Vec<String> = codes.iter().map(|code| format!("{code:?}")).collect();
    codes.join(",")
}

/// The loop `name`, on `opener` (an `HDR`-like segment, or the `NM1` itself
/// for [`Roles::Trigger`]), holding the marked `NM1` occurrence `n`.
fn party_loop(name: &str, opener: &str, roles: Roles, block: bool) -> String {
    let block = if block { r#","block":"party""# } else { "" };
    let n = |pos, fixed: String| {
        format!(r#""n":{{"segment":"NM1","pos":{pos},"max":1{block}{fixed}}}"#)
    };
    let held = |fixed| {
        format!(
            r#"{{"segment":"{opener}"}},"occurrences":{{"h":{{"segment":"{opener}","pos":1}},{}}}"#,
            n(2, fixed)
        )
    };
    let body = match roles {
        Roles::Qualifier(codes) => held(format!(
            r#","qualifier":{{"element":1,"codes":[{}]}}"#,
            quoted(codes)
        )),
        Roles::Free => held(String::new()),
        Roles::Trigger { code, again, child } => {
            let (n_type, m) = match again {
                true => (r#","qualifier":{"element":2,"codes":["2"]}"#, M),
                false => ("", ""),
            };
            format!(
                r#"{{"segment":"NM1","where":{{"1":"{code}","2":"2"}}}},"occurrences":{{{}{m}}}{}"#,
                n(1, n_type.to_string()),
                if child { C } else { "" },
            )
        }
    };
    format!(r#""{name}":{{"trigger":{body}}}"#)
}

/// A spec of one root loop `r` holding the occurrence `n`, with no table:
/// `n`'s columns are those of the automatic table `r`.
fn automatic(roles: Roles) -> Spec {
    let r = party_loop("r", "HDR", roles, true);
    Spec::from_json(&format!(r#"{{"name":"t","loops":{{{r}}},{PARTY}}}"#)).unwrap()
}

fn trigger(code: &'static str, again: bool, child: bool) -> Roles {
    Roles::Trigger { code, again, child }
}

const CLEAR: (Option<Phi>, ClassifiedBy) = (None, ClassifiedBy::Block);
const NAME: (Option<Phi>, ClassifiedBy) = (Some(Phi::Name), ClassifiedBy::Block);
const ID: (Option<Phi>, ClassifiedBy) = (Some(Phi::Id), ClassifiedBy::Block);

#[test]
fn the_block_decides_by_role_and_id_kind() {
    let nothing = (Some(Phi::Id), ClassifiedBy::Nobody);
    let cases = [
        (Roles::Qualifier(&["QC"]), 3, NAME),
        (Roles::Qualifier(&["85"]), 3, CLEAR),
        (Roles::Qualifier(&["85"]), 4, CLEAR),
        (Roles::Qualifier(&["85"]), 9, ID),
        (Roles::Qualifier(&["QC"]), 9, ID),
        (Roles::Qualifier(&["85", "QC"]), 3, NAME),
        (Roles::Qualifier(&["ZZ"]), 3, NAME),
        (Roles::Free, 3, NAME),
        (trigger("85", false, false), 3, CLEAR),
        (trigger("85", true, false), 3, CLEAR),
        (trigger("85", false, true), 3, CLEAR),
        (trigger("85", true, true), 3, NAME),
        (trigger("QC", false, false), 3, NAME),
        (Roles::Qualifier(&["QC"]), 1, CLEAR),
        (Roles::Qualifier(&["QC"]), 8, CLEAR),
        (Roles::Qualifier(&["85"]), 2, nothing),
    ];
    for (roles, element, expected) in cases {
        let spec = automatic(roles);
        let table = spec.table_in(TableSet::All, "r").unwrap().unwrap();
        let name = format!("n_nm1{element:02}");
        let index = table.columns.iter().position(|(column, _)| *column == name);
        let index = index.unwrap();
        let found = (table.phi(index), table.classified_by(index));
        assert_eq!(found, expected, "{roles:?} {name}");
    }
}

#[test]
fn a_patient_in_a_loop_opened_without_its_trigger_is_masked() {
    // The `PER` opens `r` without its trigger; the patient's `NM1` takes `n`.
    let spec = automatic(trigger("85", true, true));
    let input = b"PER*IC*X~NM1*QC*2*SECL*SECF~";
    let delimiters = Delimiters::new(b'*', b':', b'~');
    let document = Document::with_delimiters(&input[..], delimiters).unwrap();
    let mask = Mask::new(b"oxedi-test-key-0", DateMode::Year).unwrap();
    let read = |mask| {
        let (tables, _) =
            Processor::run_with(&spec, &document, mask, TableSet::All, derivation()).unwrap();
        let table = tables.iter().find(|table| table.name() == "r").unwrap();
        table.column("n_nm103").unwrap().render(0).unwrap()
    };
    assert_eq!(read(None), "SECL");
    let token = mask.text(Phi::Name, b"SECL");
    assert_eq!(read(Some(&mask)).as_bytes(), token.as_slice());
}

#[test]
fn the_837p_automatic_columns_of_a_party_take_the_blocks_state() {
    let professional = &Builtin::find("837", Version::V5010).unwrap().spec;
    let automatic = professional.automatic_tables().unwrap();
    let state = |table: &str, column: &str| {
        let def = automatic.iter().find(|def| def.name == table).unwrap();
        let index = def.columns.iter().position(|(name, _)| name == column);
        let index = index.unwrap();
        (def.phi(index), def.classified_by(index))
    };
    assert_eq!(state("2000A", "billing_provider_name_nm103"), CLEAR);
    assert_eq!(state("2000A", "billing_provider_name_nm101"), CLEAR);
    assert_eq!(state("2000A", "billing_provider_name_nm109"), ID);
    assert_eq!(state("2000B", "subscriber_name_nm103"), NAME);
    assert_eq!(state("2000B", "subscriber_name_nm109"), ID);
}

#[test]
fn no_built_in_column_is_refused() {
    let professional = Builtin::find("837", Version::V5010).unwrap();
    let (five, four) = (Spec::builtin_835(), Spec::builtin_835_4010());
    for spec in [&five, &four, &*professional.spec] {
        assert!(
            spec.automatic_tables()
                .is_ok_and(|tables| !tables.is_empty())
        );
    }
}

/// A spec whose loops `a` and `b` each hold the occurrence `n` (`a`'s with
/// the roles `a`, `b`'s with `b`'s, of the party block unless `b_block` is
/// false); table `t`, on both loops, has the column `c` written `column`.
fn declared(a: Roles, (b, b_block): (Roles, bool), column: &str) -> Result<Spec, SpecError> {
    let (a, b) = (
        party_loop("a", "HA", a, true),
        party_loop("b", "HB", b, b_block),
    );
    Spec::from_json(&format!(
        r#"{{"name":"t","loops":{{{a},{b}}},"tables":{{"t":{{"loops":["a","b"],"columns":{{"c":{column}}}}}}},{PARTY}}}"#
    ))
}

/// How the mask treats column `c` and who classified it.
fn state(spec: &Spec) -> (Option<Phi>, ClassifiedBy) {
    let table = spec.table("t").unwrap();
    (table.phi(0), table.classified_by(0))
}

/// Column `c` reading element `element` of occurrence `n`, with `word` as
/// its `phi` when given.
fn column(element: usize, word: Option<&str>) -> String {
    let phi = word.map_or(String::new(), |word| format!(r#","phi":"{word}""#));
    format!(r#"{{"occurrence":"n","element":{element}{phi}}}"#)
}

const PROVIDER: Roles = Roles::Qualifier(&["85"]);
const PATIENT: Roles = Roles::Qualifier(&["QC"]);

#[test]
fn a_column_reading_one_uncovered_occurrence_gets_nothing_from_the_block() {
    let spec = declared(PROVIDER, (PROVIDER, false), &column(3, None)).unwrap();
    assert_eq!(state(&spec), (Some(Phi::Id), ClassifiedBy::Nobody));
}

#[test]
fn a_column_reading_a_patient_and_a_provider_is_masked() {
    let spec = declared(PROVIDER, (PATIENT, true), &column(3, None)).unwrap();
    assert_eq!(state(&spec), NAME);
}

#[test]
fn clear_against_the_block_is_refused_with_its_text() {
    let refused = declared(PROVIDER, (PATIENT, true), &column(3, Some("clear")));
    assert_eq!(
        refused.unwrap_err().to_string(),
        "table \"t\" column \"c\": \"phi\": \"clear\" shows what block \"party\" masks as \"name\": \
         occurrence \"n\" of loop \"b\" reads a party whose entity code may be \"QC\", so the party \
         may be a patient; remove \"phi\" to take the block's state, or write \"phi\": \"name\""
    );
    let free = declared(PROVIDER, (Roles::Free, true), &column(9, Some("clear")));
    let text = free.unwrap_err().to_string();
    let why = "entity code no qualifier, \"where\" or trigger fixes, so";
    assert!(text.contains(why), "{text}");
}

/// A spec of the loop `r`, written `r`, with table `t` on it holding the
/// column `c` written `column`.
fn on_r(r: &str, column: &str) -> Result<Spec, SpecError> {
    let t = format!(r#""t":{{"loops":["r"],"columns":{{"c":{column}}}}}"#);
    Spec::from_json(&format!(
        r#"{{"name":"t","loops":{{{r}}},"tables":{{{t}}},{PARTY}}}"#
    ))
}

#[test]
fn a_trigger_fixes_the_role_of_its_first_segment_in_a_loop_it_opens() {
    let r = r#""r":{"trigger":{"segment":"NM1","where":{"1":"85"}},
        "occurrences":{"n":{"segment":"NM1","pos":1,"block":"party"}}}"#;
    assert_eq!(state(&on_r(r, &column(3, None)).unwrap()), CLEAR);
    let later = |phi| format!(r#"{{"occurrence":"n","element":3,"pick":"last"{phi}}}"#);
    assert_eq!(state(&on_r(r, &later("")).unwrap()), NAME);
    let text = on_r(r, &later(r#","phi":"clear""#))
        .unwrap_err()
        .to_string();
    let why = "entity code only its loop's trigger fixes, and the column's \"pick\" takes a later segment";
    assert!(text.contains(why), "{text}");
    let below = party_loop("r", "HDR", trigger("85", true, true), true);
    let text = on_r(&below, &column(3, Some("clear")))
        .unwrap_err()
        .to_string();
    let why = "child loop \"c\" can open the loop without it and the loop holds \"NM1\" again";
    assert!(text.contains(why), "{text}");
}

#[test]
fn a_trigger_that_does_not_test_the_entity_code_fixes_nothing() {
    let r = |child| {
        format!(
            r#""r":{{"trigger":{{"segment":"NM1","where":{{"2":"2"}}}},
            "occurrences":{{"n":{{"segment":"NM1","pos":1,"block":"party"}}}}{child}}}"#
        )
    };
    let clear = |pick| format!(r#"{{"occurrence":"n","element":3{pick},"phi":"clear"}}"#);
    let cases = [(r(""), clear(r#","pick":"last""#)), (r(C), clear(""))];
    let why = "entity code no qualifier, \"where\" or trigger fixes, so";
    for (r, column) in cases {
        let text = on_r(&r, &column).unwrap_err().to_string();
        assert!(text.contains(why), "{text}");
    }
}

#[test]
fn a_package_clear_on_a_providers_id_is_kept() {
    let spec = declared(PROVIDER, (PROVIDER, true), &column(9, Some("clear"))).unwrap();
    assert_eq!(state(&spec), (None, ClassifiedBy::Package));
}

#[test]
fn a_kind_written_over_a_block_clear_is_kept() {
    let spec = declared(PROVIDER, (PROVIDER, true), &column(3, Some("id"))).unwrap();
    assert_eq!(state(&spec), (Some(Phi::Id), ClassifiedBy::Package));
}

#[test]
fn a_declared_party_column_with_no_word_is_classified_by_the_block() {
    let name = declared(PROVIDER, (PROVIDER, true), &column(3, None)).unwrap();
    assert_eq!(state(&name), CLEAR);
    let id = declared(PROVIDER, (PROVIDER, true), &column(9, None)).unwrap();
    assert_eq!(state(&id), ID);
}
