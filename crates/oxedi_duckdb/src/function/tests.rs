use oxedi_core::api::{Builtin, DelimiterChoice, SegmentChoice, TableSource};

use super::shape::table_name;
use super::{Read835, ReadX12, Registered, Shape, c_message, guarded, panic_message};
use crate::builtins::{Builtins, SpecSchema};
use crate::error::ReadError;
use crate::options::{BuiltinOption, Options, SpecOption, TableChoice};
use crate::packages::stack_of;
use crate::scan::Source;

#[test]
fn a_panic_becomes_an_internal_error() {
    let result: Result<(), ReadError> = guarded(|| panic!("boom {}", 1));
    assert_eq!(
        result.map_err(|error| error.to_string()),
        Err("read_x12: internal error: boom 1".to_owned())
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
        Some("read_x12: internal error: a\\0b")
    );
}

#[test]
fn each_registered_name_starts_its_own_messages() {
    let error = ReadError::Internal {
        message: "a\0b".to_owned(),
    };
    assert_eq!((ReadX12::NAME, Read835::NAME), ("read_x12", "read_835"));
    assert_eq!(
        ReadX12::message(&error).to_str().ok(),
        Some("read_x12: internal error: a\\0b")
    );
    assert_eq!(
        Read835::message(&error).to_str().ok(),
        Some("read_835: internal error: a\\0b")
    );
}

#[test]
fn a_message_that_does_not_start_with_the_written_name_is_kept() {
    assert_eq!(
        Read835::message(&"oxedi_schema: read_x12 is named later")
            .to_str()
            .ok(),
        Some("oxedi_schema: read_x12 is named later")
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

#[test]
fn the_837p_default_table_is_its_automatic_claim_table() {
    let builtins = Builtins::load();
    let set = BuiltinOption::of(Some("837"), None, None);
    let schema = builtins.by_option(&set).unwrap();
    let name = table_name(schema, &TableChoice::SpecDefault);
    assert_eq!(name.ok(), Some("2300"));
    assert!(schema.table("2300").is_some());
}

#[test]
fn a_builtin_that_declares_no_default_table_reads_its_transaction_table() {
    let builtins = Builtins::load();
    let set = BuiltinOption::of(Some("999"), None, None);
    let schema = builtins.by_option(&set).unwrap();
    assert!(schema.spec().default_table().is_none());
    let name = table_name(schema, &TableChoice::SpecDefault);
    assert_eq!(name.ok(), Some("transaction"));
}

/// The shipped 835 guide of 5010 and its bases, then `top` when given.
fn guide_stack(top: Option<&str>) -> SpecSchema {
    let shipped = Builtin::packages()[..5].iter().copied();
    let files = shipped.chain(top).enumerate();
    let files = files.map(|(at, text)| (format!("p{at}.json"), text.as_bytes().to_vec()));
    let Ok(stack) = stack_of(files.collect()) else {
        panic!("the stack loads");
    };
    stack.schema().unwrap()
}

#[test]
fn a_stack_that_declares_no_table_reads_its_transaction_table() {
    let schema = guide_stack(None);
    let name = table_name(&schema, &TableChoice::SpecDefault);
    assert_eq!(name.ok(), Some("transaction"));
}

#[test]
fn a_stack_with_its_own_tables_and_no_default_table_names_none() {
    let views = r#"{"package":{"format":1,"id":"test/views/005010/835/X221A1","layers":["views"],
        "bases":["oxedi/guide/005010/835/X221A1"]},
        "spec":{"tables":{"payments":{"loops":["transaction"],"ref":"payment","columns":{
            "handling_code":{"segment":"BPR","element":1,"phi":"clear"}}}}}}"#;
    let schema = guide_stack(Some(views));
    let Err(ReadError::NoDefaultTable { tables }) =
        table_name(&schema, &TableChoice::SpecDefault)
    else {
        panic!("the transaction table is not one of the tables read");
    };
    assert_eq!(tables, ["payments", "edges"]);
}

/// The options of a call that reads the table `name` of the file's own version.
fn options_of(name: &str) -> Options {
    Options {
        paths: Vec::new(),
        table_name: TableChoice::Named(name.to_owned()),
        filename: false,
        spec: SpecOption::Builtin(BuiltinOption::default()),
        binary: false,
        ignore_errors: false,
        mask: None,
        delimiters: DelimiterChoice::FromHeader,
        segments: SegmentChoice::Every,
    }
}

#[test]
fn an_unknown_table_name_is_the_cores_error_with_the_diagnostics_hint() {
    let builtins = Builtins::load();
    let Err(error) = Shape::of(builtins.fallback(), &options_of("nope"), None) else {
        panic!("nope is not a table");
    };
    assert_eq!(
        error.to_string(),
        "read_x12: table \"nope\" is not a table of the spec; its tables are \"adjustments\", \
         \"claims\", \"payments\", \"provider_adjustments\", \"services\", \"edges\"; table_name may \
         also be \"diagnostics\", \"file\", \"segments\", \"elements\" or \"*\""
    );
}

#[test]
fn the_file_table_is_the_cores_columns() {
    let builtins = Builtins::load();
    let shape = Shape::of(builtins.fallback(), &options_of("file"), None).unwrap();
    assert_eq!(
        (shape.table.as_str(), shape.columns.len(), shape.types.len()),
        ("file", 9, 9)
    );
}

#[test]
fn a_range_of_segments_is_kept_by_the_tables_with_a_row_per_segment_and_refused_by_the_others() {
    let builtins = Builtins::load();
    let range = SegmentChoice::Range {
        first: 24,
        count: 1,
    };
    let ranged = |name: &str| {
        let options = Options {
            segments: range,
            ..options_of(name)
        };
        Shape::of(builtins.fallback(), &options, None).map(|shape| shape.source)
    };
    let kept = [
        ("segments", Source::Table(TableSource::Segments(range))),
        ("elements", Source::Table(TableSource::Elements(range))),
    ];
    for (name, source) in kept {
        assert_eq!(ranged(name).ok(), Some(source), "{name}");
    }
    for name in ["file", "diagnostics", "claims", "edges", "*"] {
        assert!(
            matches!(ranged(name), Err(ReadError::SegmentRangeTable { ref table }) if table == name),
            "{name}"
        );
        let every = Shape::of(builtins.fallback(), &options_of(name), None);
        assert!(every.is_ok(), "{name}");
    }
}
