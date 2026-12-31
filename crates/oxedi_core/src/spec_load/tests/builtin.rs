//! The registry of built-in specs.

use std::collections::BTreeMap;
use std::error::Error;

use super::{package_of, shipped};
use crate::document::Document;
use crate::spec::{BlockPlace, CodeName, OccurrenceDef};
use crate::spec_load::builtin::{PACKAGES, SET_HEADER, declared_in, first_named, pool, registry};
use crate::spec_load::model::SpecModel;
use crate::spec_load::package::Stack;
use crate::spec_load::{Builtin, Package, PackageId, UnknownVersion, Version};

fn selected(bytes: &[u8]) -> Version {
    let document = Document::parse(bytes.to_vec()).unwrap();
    Builtin::select(document.segments()).version
}

#[test]
fn the_fallback_is_the_first_and_named_by_default_version() {
    assert_eq!(Builtin::all()[0].version, Builtin::DEFAULT_VERSION);
    assert_eq!(Builtin::DEFAULT_VERSION, Version::ALL[0]);
    let first = &Builtin::all()[0];
    let fallback = Builtin::fallback();
    assert_eq!(
        (&fallback.transaction, fallback.version),
        (&first.transaction, first.version)
    );
}

#[test]
fn find_835_4010_gives_the_4010_editions() {
    let found = Builtin::find("835", Version::V4010).unwrap();
    let declared = found.spec.version().unwrap();
    assert!(declared.values.iter().any(|v| v == b"004010X091A1"));
}

#[test]
fn select_reads_the_declared_version() {
    let four = include_bytes!("../../../tests/fixtures/balanced_4010_sample.txt");
    let five = include_bytes!("../../../tests/fixtures/balanced_5010_sample.txt");
    assert_eq!(selected(four), Version::V4010);
    assert_eq!(selected(five), Version::V5010);
    assert_eq!(
        selected(b"ISA*00*          *00*          *ZZ*A              *ZZ*B              *200101*1200*^*00501*000000001*0*P*:~"),
        Builtin::fallback().version
    );
}

#[test]
fn the_4010_builtin_is_chosen_by_each_of_its_codes() {
    let isa = |version: &str, code: &str| {
        format!(
            "ISA*00*          *00*          *ZZ*A              *ZZ*B              *200101*1200*^*{version}*000000001*0*P*:~GS*HP*A*B*20200101*1200*1*X*{code}~"
        )
    };
    for code in ["004010X091A1", "004010X091", "004010"] {
        assert_eq!(selected(isa("00401", code).as_bytes()), Version::V4010);
    }
    assert_eq!(
        selected(isa("00501", "005010X221A1").as_bytes()),
        Version::V5010
    );
    assert_eq!(
        selected(isa("00401", "004010X092").as_bytes()),
        Builtin::fallback().version
    );
}

#[test]
fn unknown_version_display_lists_the_known() {
    let error = Builtin::find_text("835", "3070").unwrap_err();
    assert_eq!(
        error.to_string(),
        "unknown version \"3070\"; version must be one of \"5010\", \"4010\""
    );
}

#[test]
fn unknown_version_display_of_an_unknown_transaction() {
    let error = Builtin::find_text("278", "3070").unwrap_err();
    assert_eq!(
        error.to_string(),
        "no built-in spec covers transaction \"278\"; transaction must be one of \"835\", \
         \"270\", \"271\", \"276\", \"277\", \"820\", \"834\", \"837\", \"999\""
    );
}

#[test]
fn unknown_version_has_no_source() {
    let error: UnknownVersion = Builtin::find_text("835", "3070").unwrap_err();
    assert!(error.source().is_none());
}

#[test]
fn version_text_and_parse_round_trip() {
    for version in Version::ALL {
        assert_eq!(Version::parse(version.text()), Some(version));
    }
    assert_eq!(Version::V5010.text(), "5010");
    assert_eq!(Version::V4010.text(), "4010");
    assert_eq!(Version::parse("6020"), None);
}

#[test]
fn find_text_names_the_versions_as_text() {
    assert_eq!(
        Builtin::find_text("835", "4010").unwrap().version,
        Version::V4010
    );
    assert_eq!(
        Builtin::find_text("835", "6020").unwrap_err().to_string(),
        "unknown version \"6020\"; version must be one of \"5010\", \"4010\""
    );
    assert_eq!(
        Builtin::find_text("278", "5010").unwrap_err().to_string(),
        "no built-in spec covers transaction \"278\"; transaction must be one of \"835\", \
         \"270\", \"271\", \"276\", \"277\", \"820\", \"834\", \"837\", \"999\""
    );
}

#[test]
fn find_takes_a_typed_version() {
    let found = Builtin::find("835", Version::V4010).unwrap();
    assert_eq!(found.version, Version::V4010);
    assert_eq!(
        Builtin::versions("835"),
        vec![Version::V5010, Version::V4010]
    );
    assert_eq!(Builtin::DEFAULT_VERSION, Version::V5010);
}

#[test]
fn every_version_is_listed_in_all_at_its_index() {
    // The exhaustive match stops compiling when a variant is added, until the
    // index and the count here, and so `Version::ALL`, name it.
    const VARIANTS: usize = 2;
    fn index(version: Version) -> usize {
        match version {
            Version::V5010 => 0,
            Version::V4010 => 1,
        }
    }
    assert_eq!(Version::ALL.len(), VARIANTS);
    for (at, version) in Version::ALL.into_iter().enumerate() {
        assert_eq!(index(version), at);
    }
}

#[test]
fn each_builtin_spec_is_compiled_from_its_model() {
    for builtin in Builtin::all() {
        let compiled = builtin.model().unwrap().compile().unwrap();
        assert_eq!(compiled.loops(), builtin.spec.loops());
        assert_eq!(compiled.tables(), builtin.spec.tables());
    }
    let four = Builtin::find("835", Version::V4010).unwrap();
    assert_eq!(four.spec.version().unwrap().values[0], b"004010X091A1");
}

#[test]
fn the_version_read_without_compiling_is_the_specs() {
    for builtin in Builtin::all() {
        assert_eq!(builtin.declared.as_ref(), builtin.spec.version());
        assert!(builtin.declared.is_some(), "{}", builtin.id);
    }
}

#[test]
fn the_lean_read_equals_the_checked_composition() {
    let pool = shipped();
    for builtin in Builtin::all() {
        let top = package_of(&pool, builtin.id.as_str());
        let checked = Stack::resolve(top, &pool)
            .unwrap()
            .compose_checked()
            .unwrap();
        assert_eq!(builtin.model().unwrap(), checked.model);
        assert_eq!(
            builtin.model().unwrap().to_json().unwrap(),
            checked.model.to_json().unwrap()
        );
        assert_eq!(builtin.json(), checked.value);
        // Strictness is kept for the shipped texts: the strict reader takes
        // every merged built-in with no fault.
        let strict = SpecModel::from_value(&builtin.json()).unwrap();
        assert_eq!(strict, checked.model);
    }
}

#[test]
fn every_builtin_takes_its_keys_from_its_id() {
    for builtin in Builtin::all() {
        assert_eq!(Some(&builtin.transaction), builtin.id.transaction_set());
        assert_eq!(Some(&builtin.guide), builtin.id.guide());
        assert_eq!(
            Version::of_release(builtin.id.release()),
            Some(builtin.version)
        );
        let found = Builtin::get(&builtin.id).unwrap();
        assert!(std::ptr::eq(found, builtin));
    }
}

#[test]
fn the_fallback_is_named_by_its_package() {
    let fallback = Builtin::fallback();
    assert_eq!(fallback.id.as_str(), "oxedi/views/005010/835/X221A1");
    assert_eq!(fallback.transaction.as_str(), "835");
}

#[test]
fn a_version_names_its_release() {
    assert_eq!(Version::V5010.release(), "005010");
    assert_eq!(Version::V4010.release(), "004010");
    let other = PackageId::parse("x/dictionary/006020").unwrap();
    assert_eq!(Version::of_release(other.release()), None);
}

#[test]
fn get_finds_no_builtin_for_another_id() {
    let other = PackageId::parse("oxedi/guide/005010/278/X217").unwrap();
    assert!(Builtin::get(&other).is_none());
}

#[test]
fn the_packages_are_every_embedded_text_in_the_order_of_the_stacks() {
    let sorted = |texts: &[&'static str]| {
        let mut texts = texts.to_vec();
        texts.sort_unstable();
        texts
    };
    assert_eq!(sorted(Builtin::packages()), sorted(PACKAGES));
    let ids: Vec<String> = Builtin::packages()
        .iter()
        .map(|text| Package::from_json(text).unwrap().id().to_string())
        .collect();
    assert_eq!(
        ids,
        [
            "oxedi/envelope/005010",
            "oxedi/dictionary/005010",
            "oxedi/blocks/005010",
            "oxedi/transaction-set/005010/835",
            "oxedi/guide/005010/835/X221A1",
            "oxedi/views/005010/835/X221A1",
            "oxedi/envelope/004010",
            "oxedi/dictionary/004010",
            "oxedi/guide/004010/835/X091A1",
            "oxedi-full/dictionary/004010",
            "oxedi/transaction-set/004010/270",
            "oxedi/guide/004010/270/X092A1",
            "oxedi/transaction-set/004010/271",
            "oxedi/guide/004010/271/X092A1",
            "oxedi/transaction-set/004010/276",
            "oxedi/guide/004010/276/X093A1",
            "oxedi/transaction-set/005010/277",
            "oxedi/guide/005010/277/X214",
            "oxedi/transaction-set/004010/277",
            "oxedi/guide/004010/277/X093A1",
            "oxedi/guide/004010/277/X070",
            "oxedi/transaction-set/005010/820",
            "oxedi/guide/005010/820/X218",
            "oxedi/transaction-set/004010/820",
            "oxedi/guide/004010/820/X061A1",
            "oxedi/transaction-set/005010/834",
            "oxedi/guide/005010/834/X220A1",
            "oxedi/transaction-set/004010/834",
            "oxedi/guide/004010/834/X095A1",
            "oxedi/transaction-set/005010/837",
            "oxedi/guide/005010/837/X222A1",
            "oxedi/views/005010/837/X222A1",
            "oxedi/transaction-set/005010/837/X223A2",
            "oxedi/guide/005010/837/X223A2",
            "oxedi/transaction-set/004010/837/X098A1",
            "oxedi/guide/004010/837/X098A1",
            "oxedi/transaction-set/004010/837/X097A1",
            "oxedi/guide/004010/837/X097A1",
            "oxedi/transaction-set/004010/837",
            "oxedi/guide/004010/837/X096A1",
            "oxedi/transaction-set/005010/999",
            "oxedi/guide/005010/999/X231A1",
            "oxedi/guide/005010/999/X231",
        ]
    );
}

#[test]
fn the_837p_is_chosen_from_gs08() {
    let header = |gs08: &str, st01: &str| {
        format!(
            "ISA*00*          *00*          *ZZ*A              *ZZ*B              *200101*1200*^*00501*000000001*0*P*:~GS*HC*S*R*20260101*1200*1*X*{gs08}~ST*{st01}*0001*{gs08}~"
        )
    };
    let chosen = |text: String| {
        let document = Document::parse(text.into_bytes()).unwrap();
        Builtin::select(document.segments()).id.to_string()
    };
    assert_eq!(
        chosen(header("005010X222A1", "837")),
        "oxedi/views/005010/837/X222A1"
    );
    assert_eq!(
        chosen(header("005010X221A1", "835")),
        Builtin::all()[0].id.to_string()
    );
}

#[test]
fn built_ins_that_share_a_version_are_told_apart_by_the_transaction_header() {
    // The added guide takes the 837P's version from its base.
    let builtins = with_guides(&["test/guide/005010/838/X222A1"]);
    let chosen = |gs08: &str, headers: &str| {
        let text = format!(
            "ISA*00*          *00*          *ZZ*A              *ZZ*B              *200101*1200*^*00501*000000001*0*P*:~GS*HC*S*R*20260101*1200*1*X*{gs08}~{headers}"
        );
        let document = Document::parse(text.into_bytes()).unwrap();
        declared_in(&builtins, document.segments()).map(|found| found.id.to_string())
    };
    let professional = Some("oxedi/views/005010/837/X222A1".to_owned());
    let added = Some("test/guide/005010/838/X222A1".to_owned());
    assert_eq!(chosen("005010X222A1", "ST*837*1~"), professional);
    assert_eq!(chosen("005010X222A1", "ST*838*1~ST*837*2~"), added);
    for headers in ["", "ST*999*1~", "ST~"] {
        assert_eq!(chosen("005010X222A1", headers), professional, "{headers}");
    }
    assert_eq!(chosen("005010X224A2", "ST*838*1~"), None);
}

#[test]
fn every_built_in_reads_its_set_at_the_transaction_header() {
    let (id, element) = SET_HEADER;
    for builtin in Builtin::all() {
        let header = builtin.spec.segment(id).unwrap();
        let codes = &header.elements[&element].codes;
        assert_eq!(codes, &[builtin.transaction.as_str()], "{}", builtin.id);
    }
}

// The default set, then by set; the newest release first; views before none, then the latest
// guide name.
#[test]
fn the_registry_keeps_its_order() {
    let ids: Vec<&str> = Builtin::all().iter().map(|b| b.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "oxedi/views/005010/835/X221A1",
            "oxedi/guide/004010/835/X091A1",
            "oxedi/guide/004010/270/X092A1",
            "oxedi/guide/004010/271/X092A1",
            "oxedi/guide/004010/276/X093A1",
            "oxedi/guide/005010/277/X214",
            "oxedi/guide/004010/277/X093A1",
            "oxedi/guide/004010/277/X070",
            "oxedi/guide/005010/820/X218",
            "oxedi/guide/004010/820/X061A1",
            "oxedi/guide/005010/834/X220A1",
            "oxedi/guide/004010/834/X095A1",
            "oxedi/views/005010/837/X222A1",
            "oxedi/guide/005010/837/X223A2",
            "oxedi/guide/004010/837/X098A1",
            "oxedi/guide/004010/837/X097A1",
            "oxedi/guide/004010/837/X096A1",
            "oxedi/guide/005010/999/X231A1",
            "oxedi/guide/005010/999/X231",
        ]
    );
    let found = Builtin::find("837", Version::V5010).unwrap();
    assert_eq!(found.id.as_str(), "oxedi/views/005010/837/X222A1");
    assert_eq!(Builtin::versions("837"), [Version::V5010, Version::V4010]);
    let four = Builtin::find("835", Version::V4010).unwrap();
    let mut steps = four.stack.steps();
    assert!(!steps.any(|step| step.package.id().as_str().contains("/837")));
}

#[test]
fn every_builtin_on_the_blocks_package_holds_the_party_block() {
    for builtin in Builtin::all() {
        // The blocks package is of 5010, so the generated 4010 guides build on none.
        let mut steps = builtin.stack.steps();
        let on_blocks = steps.any(|step| step.package.id().as_str() == "oxedi/blocks/005010");
        assert_eq!(
            builtin.spec.block("party").is_some(),
            on_blocks,
            "{}",
            builtin.id
        );
        let Some(party) = builtin.spec.block("party") else {
            continue;
        };
        let at = |segment: &[u8], concept: &str| party.form(segment).unwrap().place(concept);
        let place = |element| {
            Some(BlockPlace {
                element,
                component: None,
            })
        };
        assert_eq!(at(b"NM1", "id"), place(9), "{}", builtin.id);
        assert_eq!(at(b"N1", "name"), place(2), "{}", builtin.id);
        assert_eq!(party.roles.len(), 20, "{}", builtin.id);
        assert_eq!(party.id_kinds.len(), 15, "{}", builtin.id);
    }
}

#[test]
fn the_party_block_marks_patient_data_by_code() {
    let party = Builtin::fallback()
        .spec
        .block("party")
        .expect("the party block");
    fn patient(codes: &BTreeMap<String, CodeName>) -> Vec<&str> {
        let marked = codes.iter().filter(|(_, name)| name.patient);
        marked.map(|(code, _)| code.as_str()).collect()
    }
    assert_eq!(patient(&party.roles), ["45", "74", "GB", "IL", "PW", "QC"]);
    assert_eq!(
        patient(&party.id_kinds),
        ["34", "HN", "II", "MI", "MR", "SY"]
    );
}

fn is_party(occurrence: &OccurrenceDef) -> bool {
    occurrence.block.as_deref() == Some("party")
}

fn is_name_segment(occurrence: &OccurrenceDef) -> bool {
    matches!(occurrence.segment.as_slice(), b"NM1" | b"N1")
}

#[test]
fn the_built_ins_mark_their_parties() {
    // The 4010 guide drops the 5010 other subscriber's name, so it marks one place less.
    for (transaction, version, marked) in [
        ("835", Version::V5010, 9),
        ("835", Version::V4010, 8),
        ("837", Version::V5010, 29),
    ] {
        let builtin = Builtin::find(transaction, version).unwrap();
        // A loop with several parents is compiled once under each: one copy per name.
        let by_name: BTreeMap<&str, &[OccurrenceDef]> = builtin
            .spec
            .loops()
            .iter()
            .map(|def| (def.name.as_str(), def.occurrences.as_slice()))
            .collect();
        let all = || by_name.values().flat_map(|found| found.iter());
        assert_eq!(
            all().filter(|o| is_party(o)).count(),
            marked,
            "{}",
            builtin.id
        );
        assert!(
            all().filter(|o| is_party(o)).all(is_name_segment),
            "{}",
            builtin.id
        );
        assert!(
            all().filter(|o| is_name_segment(o)).all(is_party),
            "{}",
            builtin.id
        );
    }
}

#[test]
fn a_built_in_is_found_by_its_set_version_and_guide() {
    let keys = [
        ("835", "5010", "X221A1"),
        ("835", "4010", "X091A1"),
        ("270", "4010", "X092A1"),
        ("271", "4010", "X092A1"),
        ("276", "4010", "X093A1"),
        ("277", "5010", "X214"),
        ("277", "4010", "X093A1"),
        ("277", "4010", "X070"),
        ("820", "5010", "X218"),
        ("820", "4010", "X061A1"),
        ("834", "5010", "X220A1"),
        ("834", "4010", "X095A1"),
        ("837", "5010", "X222A1"),
        ("837", "5010", "X223A2"),
        ("837", "4010", "X098A1"),
        ("837", "4010", "X097A1"),
        ("837", "4010", "X096A1"),
        ("999", "5010", "X231A1"),
        ("999", "5010", "X231"),
    ];
    assert_eq!(keys.len(), Builtin::all().len());
    for ((set, version, guide), known) in keys.into_iter().zip(Builtin::all()) {
        for version in [Some(version), None] {
            let found = Builtin::named(set, version, Some(guide)).unwrap();
            assert!(std::ptr::eq(found, known), "{guide}");
        }
        let unnamed = Builtin::named(set, Some(version), None).unwrap();
        assert!(std::ptr::eq(
            unnamed,
            Builtin::find_text(set, version).unwrap()
        ));
    }
}

#[test]
fn an_unknown_guide_names_the_ones_the_set_and_version_have() {
    let text = |set, version, guide| {
        let error = Builtin::named(set, version, Some(guide)).unwrap_err();
        assert!(error.source().is_none());
        error.to_string()
    };
    assert_eq!(
        text("837", Some("5010"), "X224A2"),
        "unknown guide \"X224A2\" of transaction \"837\" at version \"5010\"; guide must be \
         one of \"X222A1\", \"X223A2\""
    );
    assert_eq!(
        text("835", Some("5010"), "X091A1"),
        "unknown guide \"X091A1\" of transaction \"835\" at version \"5010\"; guide must be \
         one of \"X221A1\""
    );
    assert_eq!(
        text("835", None, "x221a1"),
        "unknown guide \"x221a1\" of transaction \"835\"; guide must be one of \"X221A1\", \
         \"X091A1\""
    );
    // The set and the version are checked first.
    assert_eq!(
        text("278", None, "X217"),
        "no built-in spec covers transaction \"278\"; transaction must be one of \"835\", \
         \"270\", \"271\", \"276\", \"277\", \"820\", \"834\", \"837\", \"999\""
    );
    assert_eq!(
        text("835", Some("3070"), "X221A1"),
        "unknown version \"3070\"; version must be one of \"5010\", \"4010\""
    );
}

/// The registry of the shipped packages and the guides `ids` name, each on the 837P's guide.
fn with_guides(ids: &[&str]) -> Vec<Builtin> {
    let guide = |id| {
        format!(
            r#"{{"package":{{"format":2,"id":"{id}","layers":["guide"],
            "bases":["oxedi/guide/005010/837/X222A1"]}},"spec":{{}}}}"#
        )
    };
    let added: Vec<String> = ids.iter().map(guide).collect();
    let texts: Vec<&str> = PACKAGES
        .iter()
        .copied()
        .chain(added.iter().map(String::as_str))
        .collect();
    registry(pool(&texts).leak())
}

#[test]
fn a_second_guide_of_one_set_and_version_is_reached_by_its_name() {
    let builtins = with_guides(&["test/guide/005010/837/X224A2"]);
    let id = |version, guide| {
        first_named(&builtins, "837", version, guide).map(|found| found.id.to_string())
    };
    let first = Ok("oxedi/views/005010/837/X222A1".to_owned());
    let second = Ok("oxedi/guide/005010/837/X223A2".to_owned());
    let added = Ok("test/guide/005010/837/X224A2".to_owned());
    for version in [None, Some("5010")] {
        assert_eq!(id(version, None), first);
        assert_eq!(id(version, Some("X222A1")), first);
        assert_eq!(id(version, Some("X223A2")), second);
        assert_eq!(id(version, Some("X224A2")), added);
    }
    assert_eq!(
        id(None, Some("X225A2")).unwrap_err().to_string(),
        "unknown guide \"X225A2\" of transaction \"837\"; guide must be one of \"X222A1\", \
         \"X224A2\", \"X223A2\", \"X098A1\", \"X097A1\", \"X096A1\""
    );
}

#[test]
fn a_transaction_set_written_for_one_guide_tops_no_built_in() {
    let package = |id, layer, base| {
        format!(
            r#"{{"package":{{"format":7,"id":"{id}","layers":["{layer}"],"bases":["{base}"]}},"spec":{{}}}}"#
        )
    };
    let set = "test/transaction-set/005010/837/X224A2";
    let added = [
        package(set, "transaction-set", "oxedi/blocks/005010"),
        package("test/guide/005010/837/X224A2", "guide", set),
    ];
    let texts: Vec<&str> = PACKAGES
        .iter()
        .copied()
        .chain(added.iter().map(String::as_str))
        .collect();
    let builtins = registry(pool(&texts).leak());
    let of_guide: Vec<&Builtin> = builtins
        .iter()
        .filter(|builtin| builtin.guide.as_str() == "X224A2")
        .collect();
    let [builtin] = of_guide.as_slice() else {
        panic!("one built-in of the guide, found {}", of_guide.len());
    };
    assert_eq!(builtin.id.as_str(), "test/guide/005010/837/X224A2");
    let ids: Vec<&str> = builtin
        .stack
        .steps()
        .map(|step| step.package.id().as_str())
        .collect();
    assert!(ids.contains(&set), "{ids:?}");
    assert!(
        !ids.contains(&"oxedi/transaction-set/005010/837"),
        "{ids:?}"
    );
}
