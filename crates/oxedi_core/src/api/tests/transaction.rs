use std::error::Error;

use crate::api::check_transaction;
use crate::document::Document;
use crate::spec::Spec;
use crate::spec::test_support;
use crate::spec_load::{Builtin, Version};

/// An interchange of one transaction whose group declares `gs08` and whose
/// header holds `st01`.
pub(super) fn interchange(gs08: &str, st01: &str) -> Vec<u8> {
    let text = format!(
        "ISA*00*          *00*          *ZZ*A              *ZZ*B              *260101*1200*^*00501*000000001*0*P*:~\
         GS*HC*A*B*20260101*1200*1*X*{gs08}~ST*{st01}*0001*{gs08}~SE*2*0001~GE*1*1~IEA*1*000000001~"
    );
    text.into_bytes()
}

fn document(gs08: &str, st01: &str) -> Document<'static> {
    Document::parse(interchange(gs08, st01)).unwrap()
}

fn professional() -> &'static Spec {
    &Builtin::find("837", Version::V5010).unwrap().spec
}

#[test]
fn an_837_file_is_refused_by_the_835_and_named_in_full() {
    let refused =
        check_transaction(&Spec::builtin_835(), &document("005010X222A1", "837")).unwrap_err();
    assert_eq!(
        refused.to_string(),
        "segment #2 ST01 holds \"837\", not a code the spec reads there (\"835\"), and the file \
         declares no version the spec covers at GS08 (\"005010X221A1\"): it is another \
         transaction set or guide than the spec reads; read it with a spec of its own"
    );
    assert!(refused.source().is_none());
}

#[test]
fn each_built_in_reads_its_own_transaction_set_only() {
    let five = document("005010X221A1", "835");
    let claim = document("005010X222A1", "837");
    let institutional = document("005010X223A2", "837");
    assert_eq!(check_transaction(&Spec::builtin_835(), &five), Ok(()));
    assert_eq!(check_transaction(&Spec::builtin_835_4010(), &five), Ok(()));
    assert_eq!(check_transaction(professional(), &claim), Ok(()));
    for (spec, file) in [
        (&Spec::builtin_835_4010(), &claim),
        (&Spec::builtin_835(), &institutional),
        (professional(), &five),
    ] {
        assert!(
            check_transaction(spec, file).is_err(),
            "{:?}",
            spec.version()
        );
    }
}

#[test]
fn a_wrong_code_under_the_specs_own_version_is_left_to_the_element_check() {
    let typo = document("005010X221A1", "853");
    assert_eq!(check_transaction(&Spec::builtin_835(), &typo), Ok(()));
}

#[test]
fn a_file_of_the_other_set_that_shares_the_version_is_refused() {
    let of = |set| &*Builtin::find(set, Version::V4010).unwrap().spec;
    let (inquiry, response) = (of("270"), of("271"));
    let file = document("004010X092A1", "271");
    assert_eq!(check_transaction(response, &file), Ok(()));
    let refused = check_transaction(inquiry, &file).unwrap_err();
    assert_eq!(
        refused.to_string(),
        "segment #2 ST01 holds \"271\", not a code the spec reads there (\"270\"), and the file \
         declares a version both transaction sets have at GS08 (\"004010X092A1\"): it is another \
         transaction set than the spec reads; read it with a spec of its own"
    );
    // A code no built-in of the version has is left to the element check.
    let typo = document("004010X092A1", "217");
    assert_eq!(check_transaction(inquiry, &typo), Ok(()));
}

#[test]
fn a_spec_that_declares_no_version_refuses_nothing() {
    let spec = test_support::spec();
    assert!(spec.version().is_none());
    assert_eq!(
        check_transaction(&spec, &document("005010X222A1", "837")),
        Ok(())
    );
}
