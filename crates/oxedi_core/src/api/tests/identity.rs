use crate::api::{Identity, builtin};
use crate::spec_load::{Builtin, UnknownBuiltin, Version};

#[test]
fn fallback_is_the_registrys_first() {
    assert_eq!(Identity::fallback(), Identity::of(Builtin::fallback()));
    assert!(std::ptr::eq(
        builtin(Identity::fallback()).unwrap(),
        Builtin::fallback()
    ));
}

#[test]
fn the_default_version_is_the_fallbacks() {
    assert_eq!(Identity::fallback().version, Builtin::DEFAULT_VERSION);
}

#[test]
fn at_finds_the_fallbacks_set_at_a_version() {
    let found = builtin(Identity::at(Version::V4010).unwrap()).unwrap();
    assert_eq!(found.version, Version::V4010);
}

#[test]
fn an_unknown_set_is_unknown_version() {
    let identity = Identity {
        transaction: "277",
        version: Version::V5010,
        guide: "X212",
    };
    assert_eq!(
        builtin(identity).unwrap_err().to_string(),
        r#"no built-in spec covers transaction "277"; transaction must be one of "835", "837""#
    );
}

#[test]
fn at_text_names_the_fallbacks_set() {
    assert_eq!(Identity::at_text("4010"), Identity::at(Version::V4010));
}

#[test]
fn an_unknown_text_is_the_registrys_unknown_version() {
    let registry =
        Builtin::find_text(Builtin::fallback().transaction.as_str(), "6020").unwrap_err();
    let error = Identity::at_text("6020").unwrap_err();
    assert_eq!(error, UnknownBuiltin::from(registry.clone()));
    assert_eq!(error.to_string(), registry.to_string());
}

#[test]
fn a_set_alone_names_its_first_built_in_and_none_is_the_fallback() {
    assert_eq!(
        Identity::of_texts(None, None, None),
        Ok(Identity::fallback())
    );
    for set in Builtin::transactions() {
        let first = Builtin::all()
            .iter()
            .find(|b| b.transaction.as_str() == set);
        assert_eq!(
            Identity::of_texts(Some(set), None, None).ok(),
            first.map(Identity::of)
        );
    }
    let professional = Identity::of_texts(Some("837"), Some("5010"), None).unwrap();
    assert_eq!(
        Identity::of_texts(Some("837"), None, None),
        Ok(professional)
    );
}

#[test]
fn an_unknown_set_or_pair_is_an_error_naming_what_was_given() {
    let error = Identity::of_texts(Some("277"), None, None).unwrap_err();
    assert_eq!(
        error.to_string(),
        r#"no built-in spec covers transaction "277"; transaction must be one of "835", "837""#
    );
    assert_eq!(
        Identity::of_texts(Some("837"), Some("4010"), None)
            .unwrap_err()
            .to_string(),
        r#"unknown version "4010" of transaction "837"; version must be one of "5010""#
    );
}

#[test]
fn a_guide_names_its_built_in_and_finds_its_version() {
    for known in Builtin::all() {
        let identity = Identity::of(known);
        assert!(std::ptr::eq(builtin(identity).unwrap(), known));
        let (set, guide) = (Some(identity.transaction), Some(identity.guide));
        for version in [None, Some(identity.version.text())] {
            assert_eq!(Identity::of_texts(set, version, guide), Ok(identity));
        }
    }
    let four = Identity::of_texts(None, None, Some("X091A1"));
    assert_eq!(four, Identity::at(Version::V4010));
}
