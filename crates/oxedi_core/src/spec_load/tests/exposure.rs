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
