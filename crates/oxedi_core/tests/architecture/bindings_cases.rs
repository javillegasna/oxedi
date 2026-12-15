//! Cases of the violations a binding's files and manifest produce.

use super::bindings::{BindingViolation, file_violations, manifest_violation, stale_pending};
use super::table::Binding;
use std::collections::BTreeSet;

const PENDING: Binding = Binding {
    name: "oxedi_duckdb",
    dir: "../oxedi_duckdb",
    pending: &["Spec"],
};

fn violations_of(source: &str) -> Vec<String> {
    let file = "crates/oxedi_duckdb/src/parse.rs";
    let (found, _) = file_violations(&PENDING, file, source);
    found.iter().map(ToString::to_string).collect()
}

#[test]
fn a_root_path_outside_the_door_says_where_and_what_to_do() {
    assert_eq!(
        violations_of("\n\n\nuse oxedi_core::Processor;"),
        [
            "oxedi_duckdb reaches the core outside the api door · crates/oxedi_duckdb/src/parse.rs:4 · oxedi_core::Processor · import it from oxedi_core::api, or add it to the door when a binding needs it"
        ]
    );
}

#[test]
fn an_alias_says_where_and_what_to_do() {
    assert_eq!(
        violations_of("use oxedi_core as core;"),
        [
            "oxedi_duckdb aliases the core crate · crates/oxedi_duckdb/src/parse.rs:1 · use oxedi_core as core · name oxedi_core::api in each path"
        ]
    );
}

#[test]
fn a_pending_root_item_is_not_reported() {
    assert!(violations_of("use oxedi_core::Spec;").is_empty());
}

#[test]
fn a_renamed_dependency_says_where_and_what_to_do() {
    let manifest =
        "[dependencies]\ncore = { path = \"../oxedi_core\", package = \"oxedi_core\" }\n";
    let found = manifest_violation(&PENDING, manifest, "");
    assert_eq!(
        found.map(|v| v.to_string()).as_deref(),
        Some(
            "oxedi_duckdb renames the core crate in its manifest · crates/oxedi_duckdb/Cargo.toml · core = { path = \"../oxedi_core\", package = \"oxedi_core\" } · depend on oxedi_core by its name"
        )
    );
}

#[test]
fn a_dependency_by_its_name_is_accepted() {
    let manifest = "[dependencies]\noxedi_core = { path = \"../oxedi_core\" }\n";
    assert_eq!(
        manifest_violation(&PENDING, manifest, ""),
        None::<BindingViolation>
    );
}

#[test]
fn a_pending_item_no_file_names_says_to_remove_it() {
    let used = BTreeSet::from(["Doc".to_owned()]);
    let found = stale_pending(&PENDING, &used);
    assert_eq!(
        found.iter().map(ToString::to_string).collect::<Vec<_>>(),
        [
            "oxedi_duckdb no longer names oxedi_core::Spec outside the api door · pending list of oxedi_duckdb in crates/oxedi_core/tests/architecture/table.rs · remove \"Spec\" from it"
        ]
    );
    assert!(stale_pending(&PENDING, &BTreeSet::from(["Spec".to_owned()])).is_empty());
}

#[test]
fn a_renamed_dependency_in_single_quotes_is_found() {
    let manifest = "core = { path = '../oxedi_core', package = 'oxedi_core' }";
    assert!(manifest_violation(&PENDING, manifest, "").is_some());
}

#[test]
fn an_extern_crate_alias_keeps_its_keyword() {
    assert_eq!(
        violations_of("extern crate oxedi_core as x;"),
        [
            "oxedi_duckdb aliases the core crate · crates/oxedi_duckdb/src/parse.rs:1 · extern crate oxedi_core as x · name oxedi_core::api in each path"
        ]
    );
}

#[test]
fn a_workspace_rename_the_binding_takes_is_found() {
    let workspace = "[workspace.dependencies]\nfoo = { package = \"oxedi_core\", path = \"crates/oxedi_core\" }\n";
    let manifest = "[dependencies]\nfoo.workspace = true\n";
    assert_eq!(
        manifest_violation(&PENDING, manifest, workspace)
            .map(|v| v.to_string())
            .as_deref(),
        Some(
            "oxedi_duckdb takes the core crate from a renamed entry of [workspace.dependencies] in the root Cargo.toml · foo = { package = \"oxedi_core\", path = \"crates/oxedi_core\" } · name the entry oxedi_core, without package"
        )
    );
}

#[test]
fn a_workspace_rename_no_binding_takes_is_accepted() {
    let workspace = "foo = { package = \"oxedi_core\", path = \"crates/oxedi_core\" }\n";
    let manifest = "[dependencies]\nserde.workspace = true\n";
    assert_eq!(
        manifest_violation(&PENDING, manifest, workspace),
        None::<BindingViolation>
    );
}

#[test]
fn a_workspace_rename_taken_as_an_inline_table_without_spaces_is_found() {
    let workspace = "foo = { package = \"oxedi_core\", path = \"crates/oxedi_core\" }\n";
    let manifest = "[dependencies]\nfoo={workspace=true}\n";
    assert!(manifest_violation(&PENDING, manifest, workspace).is_some());
}
