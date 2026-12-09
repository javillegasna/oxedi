use oxedi_core::api::DelimiterChoice;

use super::{Shape, c_message, guarded, panic_message, table_name};
use crate::builtins::Builtins;
use crate::error::ReadError;
use crate::options::{Options, SpecOption, TableChoice, VersionOption};

#[test]
fn a_panic_becomes_an_internal_error() {
    let result: Result<(), ReadError> = guarded(|| panic!("boom {}", 1));
    assert_eq!(
        result.map_err(|error| error.to_string()),
        Err("read_835: internal error: boom 1".to_owned())
    );
}

#[test]
fn an_error_passes_through() {
    let result: Result<(), ReadError> = guarded(|| Err(ReadError::EmptyPathList));
    assert!(matches!(result, Err(ReadError::EmptyPathList)));
}

#[test]
fn panic_payloads_without_text() {
    assert_eq!(panic_message(&42u8), "a panic without a message");
    assert_eq!(panic_message(&"static"), "static");
}

#[test]
fn nul_bytes_are_written_out() {
    let error = ReadError::Internal {
        message: "a\0b".to_owned(),
    };
    assert_eq!(
        c_message(&error).to_str().ok(),
        Some("read_835: internal error: a\\0b")
    );
}

#[test]
fn without_table_name_the_spec_default_table_is_read() {
    let builtins = Builtins::load();
    for builtin in builtins.of_the_fallback_set() {
        let expected = builtin.spec().default_table();
        assert!(
            expected.is_some(),
            "{}",
            builtin.version().unwrap_or_default()
        );
        assert_eq!(
            table_name(builtin, &TableChoice::SpecDefault).ok(),
            expected
        );
        assert!(builtin.table(expected.unwrap_or_default()).is_some());
    }
}

#[test]
fn a_named_table_is_read_as_named() {
    let builtins = Builtins::load();
    let choice = TableChoice::Named("diagnostics".to_owned());
    assert_eq!(
        table_name(builtins.fallback(), &choice).ok(),
        Some("diagnostics")
    );
}

/// The options of a call that reads the table `name` of the file's own version.
fn options_of(name: &str) -> Options {
    Options {
        paths: Vec::new(),
        table_name: TableChoice::Named(name.to_owned()),
        filename: false,
        spec: SpecOption::Builtin(VersionOption::FromFile),
        binary: false,
        ignore_errors: false,
        mask: None,
        delimiters: DelimiterChoice::FromHeader,
    }
}

#[test]
fn an_unknown_table_name_is_the_cores_error_with_the_diagnostics_hint() {
    let builtins = Builtins::load();
    let Err(error) = Shape::of(builtins.fallback(), &options_of("nope")) else {
        panic!("nope is not a table");
    };
    assert_eq!(
        error.to_string(),
        "read_835: table \"nope\" is not a table of the spec; its tables are \"adjustments\", \
         \"claims\", \"payments\", \"provider_adjustments\", \"services\", \"edges\"; table_name may \
         also be \"diagnostics\", \"file\" or \"segments\""
    );
}

#[test]
fn the_segments_raw_is_a_blob_whatever_binary_says() {
    let builtins = Builtins::load();
    let shape = Shape::of(builtins.fallback(), &options_of("segments")).unwrap();
    let types: Vec<_> = shape.types.iter().map(ToString::to_string).collect();
    assert_eq!(
        types.join(" "),
        "BIGINT VARCHAR BIGINT BIGINT BLOB VARCHAR BIGINT"
    );
}

#[test]
fn the_file_table_is_the_cores_columns() {
    let builtins = Builtins::load();
    let shape = Shape::of(builtins.fallback(), &options_of("file")).unwrap();
    assert_eq!(
        (shape.table.as_str(), shape.columns.len(), shape.types.len()),
        ("file", 8, 8)
    );
}
