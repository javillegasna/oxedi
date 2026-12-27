use oxedi_core::api::{Builtin, Identity, Validation, Version, validate};

use super::error::ListFault;
use super::{PackagesError, stack_of};
use crate::builtins::Builtins;

fn texts(indexes: &[usize]) -> Vec<(String, Vec<u8>)> {
    let packages = Builtin::packages();
    indexes
        .iter()
        .map(|i| (format!("p{i}.json"), packages[*i].as_bytes().to_vec()))
        .collect()
}

fn builtin_tables(identity: Identity<'_>) -> Vec<crate::builtins::SchemaTable> {
    let builtins = Builtins::load();
    let Ok(schema) = builtins.by_identity(identity) else {
        panic!("the built-in is described");
    };
    schema.tables.to_vec()
}

fn tables_of(indexes: &[usize]) -> (String, Vec<crate::builtins::SchemaTable>) {
    let Ok(stack) = stack_of(texts(indexes)) else {
        panic!("the stack loads");
    };
    let top = stack.top.clone();
    (top, stack.schema().unwrap().tables.to_vec())
}

#[test]
fn the_shipped_5010_stack_loads_as_the_builtin() {
    let (top, tables) = tables_of(&[0, 1, 2, 3, 4, 5]);
    assert_eq!(top, "oxedi/views/005010/835/X221A1");
    assert_eq!(tables, builtin_tables(Identity::fallback()));
}

#[test]
fn the_4010_stack_loads_with_its_top_last() {
    let (top, tables) = tables_of(&[0, 1, 2, 3, 4, 5, 6, 7, 8]);
    assert_eq!(top, "oxedi/guide/004010/835/X091A1");
    assert_eq!(
        tables,
        builtin_tables(Identity::at(Version::V4010).unwrap())
    );
}

#[test]
fn the_pool_order_does_not_matter() {
    let (top, tables) = tables_of(&[0, 3, 2, 1, 4, 5]);
    assert_eq!(top, "oxedi/views/005010/835/X221A1");
    assert_eq!(tables, builtin_tables(Identity::fallback()));
}

#[test]
fn a_top_alone_names_the_missing_base() {
    let views = Builtin::packages()[5];
    let Err(error) = stack_of(texts(&[5])) else {
        panic!("the views package needs its bases");
    };
    let Validation::No(core) = validate(views, &[]) else {
        panic!("the views package alone does not load");
    };
    assert_eq!(
        error.to_string(),
        format!(
            "packages [\"p5.json\"] do not load as a stack (the last file is the top, the \
             others its bases): {core}"
        )
    );
}

#[test]
fn an_empty_list_is_refused() {
    assert!(matches!(stack_of(Vec::new()), Err(PackagesError::Empty)));
}

#[test]
fn bytes_that_are_not_utf8() {
    let result = stack_of(vec![("bad.json".to_owned(), vec![b'{', 0xff])]);
    assert!(matches!(
        result,
        Err(PackagesError::NotText { valid_up_to: 1, .. })
    ));
}

#[test]
fn a_list_fault_is_the_packages_error_of_its_kind() {
    let found = "INTEGER".to_owned();
    assert!(matches!(
        PackagesError::from(ListFault::Empty),
        PackagesError::Empty
    ));
    assert!(matches!(
        PackagesError::from(ListFault::Null { position: 2 }),
        PackagesError::NullPath { position: 2 }
    ));
    assert!(matches!(
        PackagesError::from(ListFault::Type { found }),
        PackagesError::PathType { .. }
    ));
}

#[test]
fn every_text_in_full() {
    let cases = [
        (
            PackagesError::Empty,
            "packages must not be empty; give the package files, bases first and the top last",
        ),
        (
            PackagesError::NullPath { position: 2 },
            "every path of packages must be a string; path 2 is NULL",
        ),
        (
            PackagesError::PathType {
                found: "VARCHAR".to_owned(),
            },
            "packages must be a list of VARCHAR; found VARCHAR",
        ),
        (
            PackagesError::WithVersion {
                version: "4010".to_owned(),
            },
            "packages and version both name the spec (version \"4010\"); give packages for a \
             stack of your own or version for a built-in, not both",
        ),
        (
            PackagesError::WithTransaction {
                transaction: "837".to_owned(),
            },
            "packages and transaction both name the spec (transaction \"837\"); give packages \
             for a stack of your own or transaction for a built-in, not both",
        ),
        (
            PackagesError::WithGuide {
                guide: "X222A1".to_owned(),
            },
            "packages and guide both name the spec (guide \"X222A1\"); give packages for a \
             stack of your own or guide for a built-in, not both",
        ),
        (
            PackagesError::Tables {
                top: "t".to_owned(),
                source: oxedi_core::api::AutomaticTablesError::NameOfAutomaticTable {
                    name: "2300".to_owned(),
                },
            },
            "packages: the stack topped by \"t\" declares no table, and the tables of its \
             loops cannot be derived: table \"2300\": the name \"2300\" is taken by an \
             automatic table, which each loop that repeats and each segment that repeats inside \
             a loop gets; choose another name",
        ),
        (
            PackagesError::File {
                file: "a.json".to_owned(),
                step: "open",
                message: "No files found".to_owned(),
            },
            "packages: could not open \"a.json\": No files found",
        ),
        (
            PackagesError::NotText {
                file: "a.json".to_owned(),
                valid_up_to: 1,
            },
            "packages: \"a.json\" is not UTF-8 text (the first invalid byte is at offset 1); a \
             package is JSON text",
        ),
    ];
    for (error, text) in cases {
        assert_eq!(error.to_string(), text);
    }
}

#[test]
fn no_packages_error_chains_its_source() {
    let Err(error) = stack_of(texts(&[5])) else {
        panic!("the views package needs its bases");
    };
    assert!(std::error::Error::source(&error).is_none());
}
