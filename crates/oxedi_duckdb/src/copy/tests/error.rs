use std::error::Error;

use libduckdb_sys as ffi;
use oxedi_core::api::{
    Builtin, CellError, ColumnType, DelimiterLength, DelimiterRole, Envelope, FloatForDecimal,
    RowError, UnknownColumn, UnknownTable, WriteError,
};

use super::super::error::{CopyError, DelimitersError};
use super::super::options::{OPTIONS, REQUIRED};
use crate::packages::PackagesError;
use crate::value::primitive_name;

const DECIMAL: ColumnType = ColumnType::Decimal128 {
    precision: 38,
    scale: 2,
};

fn text(error: CopyError) -> String {
    error.to_string()
}

#[test]
fn unknown_option() {
    assert_eq!(
        text(CopyError::UnknownOption {
            name: "header".to_owned(),
            known: OPTIONS,
        }),
        "edi835: unknown option \"header\"; the options are \"sender_id\", \"receiver_id\", \
         \"date\", \"time\", \"sender_qualifier\", \"receiver_qualifier\", \"usage_indicator\", \
         \"control_number\", \"application_sender\", \"application_receiver\", \"delimiters\", \
         \"line_break\", \"version\", \"packages\""
    );
}

#[test]
fn file_option() {
    assert_eq!(
        text(CopyError::FileOption {
            name: "compression".to_owned(),
            reason: "the format writes one uncompressed file; compress it afterwards",
        }),
        "edi835: the option \"compression\" does not apply: the format writes one uncompressed \
         file; compress it afterwards"
    );
}

#[test]
fn missing_option() {
    assert_eq!(
        text(CopyError::MissingOption {
            name: "date",
            required: REQUIRED,
        }),
        "edi835: the option \"date\" is required; every one of \"sender_id\", \"receiver_id\", \
         \"date\", \"time\" must be given"
    );
}

#[test]
fn no_value() {
    assert_eq!(
        text(CopyError::NoValue { name: "sender_id" }),
        "edi835: the option \"sender_id\" needs a value"
    );
}

#[test]
fn option_value() {
    assert_eq!(
        text(CopyError::OptionValue {
            name: "control_number",
            value: "INTEGER -1".to_owned(),
            expected: "a whole number from 0 to 18446744073709551615",
        }),
        "edi835: the option \"control_number\" is INTEGER -1; it must be a whole number from 0 \
         to 18446744073709551615"
    );
}

#[test]
fn envelope() {
    let source = Envelope::time_of(10, 30, 0, 500_000_000).unwrap_err();
    assert_eq!(
        text(CopyError::Envelope {
            name: "time",
            value: "TIME 10:30:00.5".to_owned(),
            source,
        }),
        "edi835: the option \"time\" is TIME 10:30:00.5: time 10:30:00.5 has a fraction of a \
         second; the envelope holds whole seconds"
    );
}

#[test]
fn output_when_the_size_cannot_be_measured() {
    assert_eq!(
        text(CopyError::Output {
            path: "s3://bucket/out.835".to_owned(),
            step: "measured",
            message: "the file size is unknown".to_owned(),
        }),
        "edi835: \"s3://bucket/out.835\" could not be measured: the file size is unknown"
    );
}

#[test]
fn packages_wraps_the_packages_error() {
    let error = CopyError::Packages {
        source: PackagesError::Empty,
    };
    assert_eq!(
        text(error),
        "edi835: packages must not be empty; give the package files, bases first and the top last"
    );
}

#[test]
fn packages_does_not_chain_its_source() {
    let error = CopyError::Packages {
        source: PackagesError::Empty,
    };
    assert!(error.source().is_none());
}

#[test]
fn unknown_version() {
    let error = CopyError::UnknownVersion {
        source: Builtin::find_text("835", "3070").unwrap_err(),
    };
    assert_eq!(
        error.to_string(),
        "edi835: unknown version \"3070\"; version must be one of \"5010\", \"4010\""
    );
    assert!(error.source().is_none());
}

#[test]
fn delimiters() {
    let error = CopyError::Delimiters(DelimitersError::Length(DelimiterLength {
        role: DelimiterRole::Element,
        bytes: b"**".to_vec(),
    }));
    assert_eq!(
        text(error),
        "edi835: delimiter element must be exactly one byte, got 2 bytes: \"**\""
    );
}

#[test]
fn no_delimiters_error_chains_its_source() {
    let error = DelimitersError::NotStruct {
        value: "VARCHAR \"|\"".to_owned(),
    };
    assert!(error.source().is_none());
}

#[test]
fn column_count() {
    assert_eq!(
        text(CopyError::ColumnCount { found: 2 }),
        "edi835: the query returns 2 columns; it must return one, a STRUCT with one field per \
         table, such as SELECT {'claims': (SELECT list(c ORDER BY c.\"row\") FROM claims c)}"
    );
}

#[test]
fn not_struct() {
    assert_eq!(
        text(CopyError::NotStruct {
            found: "STRUCT(row BIGINT)[]".to_owned(),
        }),
        "edi835: the query's column is STRUCT(row BIGINT)[]; it must be a STRUCT with one field \
         per table, such as SELECT {'claims': (SELECT list(c ORDER BY c.\"row\") FROM claims c)}"
    );
}

#[test]
fn not_rows() {
    assert_eq!(
        text(CopyError::NotRows {
            table: "claims".to_owned(),
            found: "VARCHAR[]".to_owned(),
        }),
        "edi835: table \"claims\" is VARCHAR[]; it must be a list of structs holding the \
         table's rows, such as (SELECT list(c ORDER BY c.\"row\") FROM claims c)"
    );
}

#[test]
fn unknown_table_reads_as_python() {
    let error = CopyError::Write(WriteError::UnknownTable(UnknownTable {
        name: "nope".to_owned(),
        tables: vec!["claims".to_owned(), "payments".to_owned()],
    }));
    assert_eq!(
        error.to_string(),
        "edi835: table \"nope\" is not a table of the spec; its tables are \"claims\", \
         \"payments\""
    );
    assert!(error.source().is_none());
}

#[test]
fn field_type() {
    assert_eq!(
        text(CopyError::FieldType {
            table: "claims".to_owned(),
            field: "charge_amount".to_owned(),
            found: "VARCHAR".to_owned(),
            expected: DECIMAL,
        }),
        "edi835: table \"claims\" field \"charge_amount\" is VARCHAR; the spec's column is \
         decimal128(38, 2), which takes DECIMAL or an integer type"
    );
    assert_eq!(
        text(CopyError::FieldType {
            table: "synthetic_table".to_owned(),
            field: "transmission_time".to_owned(),
            found: "VARCHAR".to_owned(),
            expected: ColumnType::Time32,
        }),
        "edi835: table \"synthetic_table\" field \"transmission_time\" is VARCHAR; the spec's \
         column is time32 (seconds), which takes TIME or TIME_NS in whole seconds"
    );
}

#[test]
fn field_type_names_a_type_outside_the_common_ones() {
    let field_type = |found: String| {
        text(CopyError::FieldType {
            table: "claims".to_owned(),
            field: "charge_amount".to_owned(),
            found,
            expected: DECIMAL,
        })
    };
    assert_eq!(
        field_type(primitive_name(ffi::DUCKDB_TYPE_DUCKDB_TYPE_BIT)),
        "edi835: table \"claims\" field \"charge_amount\" is BIT; the spec's column is \
         decimal128(38, 2), which takes DECIMAL or an integer type"
    );
    assert_eq!(
        field_type(primitive_name(9999)),
        "edi835: table \"claims\" field \"charge_amount\" is an unknown DuckDB type (id 9999); \
         the spec's column is decimal128(38, 2), which takes DECIMAL or an integer type"
    );
}

#[test]
fn float_for_decimal() {
    assert_eq!(
        text(CopyError::FloatForDecimal {
            table: "claims".to_owned(),
            field: "charge_amount".to_owned(),
            sql: "DOUBLE".to_owned(),
            source: FloatForDecimal { column: DECIMAL },
        }),
        "edi835: table \"claims\" field \"charge_amount\" is DOUBLE: a float may not hold the \
         spec's decimal128(38, 2) values exactly; give decimal values; cast it to DECIMAL"
    );
}

#[test]
fn value() {
    assert_eq!(
        text(CopyError::Value {
            table: "claims".to_owned(),
            column: "charge_amount".to_owned(),
            row: 4,
            reason: "1234 at scale 3 has more decimals than the column's scale 2".to_owned(),
        }),
        "edi835: table \"claims\" column \"charge_amount\" row index 4: 1234 at scale 3 has more \
         decimals than the column's scale 2"
    );
}

#[test]
fn row_does_not_chain_its_source() {
    let error = CopyError::Row(RowError::Cell {
        table: "claims".to_owned(),
        column: "claim_id".to_owned(),
        source: CellError::BinaryOverflow {
            bytes: 2_147_483_648,
        },
    });
    assert_eq!(
        error.to_string(),
        "edi835: table \"claims\" column \"claim_id\": a binary column holds at most 2147483647 \
         bytes; this value would bring it to 2147483648"
    );
    assert!(error.source().is_none());
}

#[test]
fn write_does_not_chain_its_source() {
    let error = CopyError::Write(WriteError::UnknownColumn(UnknownColumn {
        table: "claims".to_owned(),
        column: "nope".to_owned(),
        columns: vec!["row".to_owned(), "segment".to_owned()],
    }));
    assert_eq!(
        error.to_string(),
        "edi835: table \"claims\" has no column \"nope\" in the spec; its columns are \"row\", \
         \"segment\""
    );
    assert!(error.source().is_none());
}

#[test]
fn second_file() {
    assert_eq!(
        text(CopyError::SecondFile {
            path: "out/p=2/data_0.".to_owned(),
        }),
        "edi835: the COPY asks for a second file, \"out/p=2/data_0.\", but the format writes all \
         the rows as one interchange in one file; PARTITION_BY and PER_THREAD_OUTPUT do not apply"
    );
}

#[test]
fn output() {
    let error = CopyError::Output {
        path: "s3://bucket/out.835".to_owned(),
        step: "written",
        message: "access denied".to_owned(),
    };
    assert_eq!(
        error.to_string(),
        "edi835: \"s3://bucket/out.835\" could not be written: access denied"
    );
    assert!(error.source().is_none());
}

#[test]
fn internal() {
    assert_eq!(
        text(CopyError::Internal {
            message: "boom".to_owned(),
        }),
        "edi835: internal error: boom"
    );
}
