use std::sync::Arc;

use oxedi_core::api::{Builtin, Identity};

use super::{Builtins, LookupError, Origin, SpecSchema};
use crate::options::BuiltinOption;
use crate::scan::BoundSpec;

const TABLES: [&str; 6] = [
    "adjustments",
    "claims",
    "edges",
    "payments",
    "provider_adjustments",
    "services",
];

#[test]
fn the_cache_holds_every_builtin() {
    let builtins = Builtins::load();
    assert_eq!(builtins.iter().count(), Builtin::all().len());
    for known in Builtin::all() {
        let Some(schema) = builtins.schema_of(known) else {
            panic!("version {} has no schema", known.version.text());
        };
        assert_eq!(schema.version(), Some(known.version.text()));
    }
}

#[test]
fn a_version_text_finds_its_schema() {
    let builtins = Builtins::load();
    let identity = Identity::at_text("4010").unwrap();
    assert_eq!(
        builtins
            .by_identity(identity)
            .ok()
            .and_then(|b| b.version()),
        Some("4010")
    );
}

#[test]
fn an_unknown_version_is_the_cores() {
    let builtins = Builtins::load();
    let core = Builtin::find_text("835", "3070").unwrap_err();
    let Err(error) = builtins.by_option(&BuiltinOption::of(None, Some("3070"), None)) else {
        panic!("3070 is not a built-in");
    };
    assert_eq!(error.split().unwrap().to_string(), core.to_string());
}

#[test]
fn every_builtin_projects_the_same_tables_with_the_same_columns() {
    let builtins = Builtins::load();
    let default = builtins.fallback();
    let mut names = default.table_names();
    names.sort();
    assert_eq!(names, TABLES);
    assert_eq!(builtins.of_the_fallback_set().count(), 2);
    for builtin in builtins.of_the_fallback_set() {
        assert_eq!(
            builtin.tables,
            default.tables,
            "version {}",
            builtin.version().unwrap_or_default()
        );
    }
}

#[test]
fn a_table_is_found_by_name() {
    let builtins = Builtins::load();
    let claims = builtins.fallback().table("claims");
    assert_eq!(claims.map(|t| t.name.as_str()), Some("claims"));
    assert!(claims.is_some_and(|t| t.columns.iter().any(|(name, _)| name == "claim_id")));
    assert!(builtins.fallback().table("nope").is_none());
}

#[test]
fn an_undescribed_builtin_is_an_internal_error_that_says_what_to_do() {
    assert_eq!(
        LookupError::Undescribed("5010").split().unwrap_err(),
        "the schema cache has no entry for the built-in of version 5010; it is built from \
         every built-in of the core, so this is a bug: report it"
    );
}

#[test]
fn a_schema_of_a_spec_equals_the_builtins() {
    let builtins = Builtins::load();
    let Ok(builtin) = builtins.by_identity(Identity::fallback()) else {
        panic!("the default built-in is described");
    };
    let known = Builtin::all()
        .iter()
        .find(|known| Identity::of(known) == Identity::fallback());
    let Some(known) = known else {
        panic!("the default built-in exists");
    };
    let schema = SpecSchema::of_spec(Origin::Packages, Arc::clone(&known.spec)).unwrap();
    assert_eq!(schema.table_names(), builtin.table_names());
    assert_eq!(schema.tables, builtin.tables);
}

#[test]
fn bound_spec_is_given_for_a_named_version_or_guide() {
    let builtins = Builtins::load();
    let schema = builtins.fallback();
    for (version, guide) in [(Some("4010"), None), (None, Some("X091A1"))] {
        let named = BuiltinOption::of(None, version, guide).bound_spec(schema);
        assert!(matches!(named, BoundSpec::Given(..)));
    }
    let BoundSpec::Declared { bound } = BuiltinOption::default().bound_spec(schema) else {
        panic!("a version read from the file is declared");
    };
    assert_eq!(bound, Identity::fallback());
}

#[test]
fn every_builtin_is_described_and_one_that_declares_no_table_gives_the_derived_ones() {
    for builtin in Builtin::all() {
        let origin = Origin::Builtin(builtin);
        assert!(SpecSchema::of_spec(origin, Arc::clone(&builtin.spec)).is_ok());
    }
    let builtins = Builtins::load();
    let set = BuiltinOption::of(Some("837"), None, None);
    let schema = builtins.by_option(&set).unwrap();
    let names = schema.table_names();
    assert_eq!(names.len(), 54);
    for name in ["edges", "2300", "2400", "parties"] {
        assert!(names.iter().any(|known| known == name), "{name}");
    }
    assert_eq!(builtins.fallback().table_names().len(), 6);
}
