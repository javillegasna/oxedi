use oxedi_core::api::{Builtin, Identity};

use super::{Builtins, LookupError};
use crate::options::VersionOption;

const TABLES: [&str; 5] = [
    "adjustments",
    "claims",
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
        assert_eq!(schema.version(), known.version.text());
    }
}

#[test]
fn a_version_text_finds_its_schema() {
    let builtins = Builtins::load();
    let identity = Identity::at_text("4010").unwrap();
    assert_eq!(
        builtins.by_identity(identity).map(|b| b.version()).ok(),
        Some("4010")
    );
}

#[test]
fn an_unknown_version_is_the_cores() {
    let builtins = Builtins::load();
    let core = Builtin::find_text("835", "3070").unwrap_err();
    let Err(error) = builtins.by_option(&VersionOption::Named("3070".to_owned())) else {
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
    for builtin in builtins.iter() {
        assert_eq!(
            builtin.tables,
            default.tables,
            "version {}",
            builtin.version()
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
