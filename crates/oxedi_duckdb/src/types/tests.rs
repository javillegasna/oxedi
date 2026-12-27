use oxedi_core::api::{ColumnType, NestedType};

use super::SqlType;

fn of(kind: ColumnType, binary: bool) -> Result<SqlType, String> {
    SqlType::of("t", "c", &kind.into(), binary).map_err(|error| error.to_string())
}

#[test]
fn text_is_varchar_unless_binary() {
    assert_eq!(of(ColumnType::Binary, false), Ok(SqlType::Varchar));
    assert_eq!(of(ColumnType::Binary, true), Ok(SqlType::Blob));
}

#[test]
fn integers_are_bigint_whatever_their_scale() {
    assert_eq!(
        of(ColumnType::Int64 { scale: 0 }, false),
        Ok(SqlType::Bigint)
    );
    assert_eq!(
        of(ColumnType::Int64 { scale: 2 }, true),
        Ok(SqlType::Bigint)
    );
}

#[test]
fn decimals_keep_width_and_scale() {
    assert_eq!(
        of(
            ColumnType::Decimal128 {
                precision: 38,
                scale: 2
            },
            false
        ),
        Ok(SqlType::Decimal {
            width: 38,
            scale: 2
        })
    );
}

#[test]
fn a_decimal_not_stored_as_hugeint_is_refused() {
    assert_eq!(
        of(
            ColumnType::Decimal128 {
                precision: 18,
                scale: 2
            },
            false
        ),
        Err("read_x12: table \"t\", column \"c\": the core type decimal128(18, 2) has no DuckDB type".to_owned())
    );
}

#[test]
fn dates_and_times() {
    assert_eq!(of(ColumnType::Date32, false), Ok(SqlType::Date));
    assert_eq!(of(ColumnType::Time32, false), Ok(SqlType::Time));
}

#[test]
fn types_display_as_describe_writes_them() {
    let written: Vec<String> = [
        SqlType::Bigint,
        SqlType::Varchar,
        SqlType::Blob,
        SqlType::Date,
        SqlType::Time,
        SqlType::Decimal {
            width: 38,
            scale: 2,
        },
    ]
    .iter()
    .map(ToString::to_string)
    .collect();
    assert_eq!(
        written,
        ["BIGINT", "VARCHAR", "BLOB", "DATE", "TIME", "DECIMAL(38,2)"]
    );
}

#[test]
fn a_list_of_records_is_a_list_of_struct() {
    let fields = vec![
        ("ctx01_01".to_owned(), ColumnType::Binary.into()),
        ("Day".to_owned(), ColumnType::Date32.into()),
    ];
    let kind = NestedType::list_of(NestedType::Struct(fields));
    let sql = SqlType::try_of(&kind, true).unwrap();
    assert_eq!(sql.to_string(), "STRUCT(ctx01_01 BLOB, \"Day\" DATE)[]");
}

#[test]
fn a_list_of_a_decimal_duckdb_cannot_hold_is_refused() {
    let narrow = ColumnType::Decimal128 {
        precision: 18,
        scale: 2,
    };
    assert_eq!(SqlType::try_of(&NestedType::list_of(narrow), false), None);
}
