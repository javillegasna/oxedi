use super::*;
use proptest::prelude::*;

#[test]
fn a_bitmap_packs_bits_least_significant_first() {
    let mut bitmap = Bitmap::new();
    for valid in [true, false, true, true, false, false, false, false, true] {
        bitmap.push(valid);
    }
    assert_eq!(bitmap.len(), 9);
    assert_eq!(bitmap.as_bytes(), &[0b0000_1101, 0b0000_0001]);
    assert_eq!(bitmap.get(0), Some(true));
    assert_eq!(bitmap.get(1), Some(false));
    assert_eq!(bitmap.get(8), Some(true));
    assert_eq!(bitmap.get(9), None);
    assert_eq!(bitmap.unset_count(), 5);
    assert!(Bitmap::new().is_empty());
}

#[test]
fn a_binary_column_keeps_arrow_offsets_and_repeats_them_for_nulls() {
    let mut column = ColumnData::new(ColumnType::Binary);
    column.push(Cell::Binary(b"AB")).unwrap();
    column.push_null();
    column.push(Cell::Binary(b"")).unwrap();
    column.push(Cell::Binary(b"CDE")).unwrap();
    assert_eq!(
        column.column(),
        &Column::Binary {
            offsets: vec![0, 2, 2, 2, 5],
            data: b"ABCDE".to_vec()
        }
    );
    assert_eq!(column.validity().as_bytes(), &[0b1101]);
    assert_eq!(column.get(0), Some(Cell::Binary(b"AB")));
    assert_eq!(column.get(1), Some(Cell::Null));
    assert_eq!(column.get(2), Some(Cell::Binary(b"")));
    assert_eq!(column.get(3), Some(Cell::Binary(b"CDE")));
    assert_eq!(column.get(4), None);
    assert_eq!((column.len(), column.null_count()), (4, 1));
}

#[test]
fn cells_render_as_text_by_column_type() {
    let rendered = |kind: ColumnType, cells: &[Cell<'_>]| -> Vec<String> {
        let mut column = ColumnData::new(kind);
        for &cell in cells {
            column.push(cell).unwrap();
        }
        (0..column.len())
            .map(|row| column.render(row).unwrap())
            .collect()
    };
    assert_eq!(
        rendered(ColumnType::Binary, &[Cell::Binary(b"HC:99213"), Cell::Null]),
        vec!["HC:99213", "∅"]
    );
    assert_eq!(
        rendered(ColumnType::Int64 { scale: 2 }, &[Cell::Int64(-42)]),
        vec!["-42"]
    );
    assert_eq!(
        rendered(
            ColumnType::Decimal128 {
                precision: 38,
                scale: 2
            },
            &[
                Cell::Decimal128(12345),
                Cell::Decimal128(-5),
                Cell::Decimal128(0)
            ]
        ),
        vec!["123.45", "-0.05", "0.00"]
    );
    assert_eq!(
        rendered(
            ColumnType::Decimal128 {
                precision: 38,
                scale: 0
            },
            &[Cell::Decimal128(7)]
        ),
        vec!["7"]
    );
    assert_eq!(
        rendered(ColumnType::Date32, &[Cell::Date32(0), Cell::Date32(19_782)]),
        vec!["1970-01-01", "2024-02-29"]
    );
    assert_eq!(
        rendered(ColumnType::Time32, &[Cell::Time32(45_045)]),
        vec!["12:30:45"]
    );
    assert_eq!(ColumnData::new(ColumnType::Binary).render(0), None);
}

#[test]
fn fixed_width_columns_hold_zero_under_a_null() {
    let mut column = ColumnData::new(ColumnType::Decimal128 {
        precision: 38,
        scale: 2,
    });
    column.push(Cell::Decimal128(-1250)).unwrap();
    column.push(Cell::Null).unwrap();
    assert_eq!(
        column.column(),
        &Column::Decimal128 {
            values: vec![-1250, 0],
            precision: 38,
            scale: 2
        }
    );
    assert_eq!(column.get(1), Some(Cell::Null));
}

#[test]
fn dates_and_times_out_of_range_render_as_raw_numbers() {
    let mut dates = ColumnData::new(ColumnType::Date32);
    for days in [i32::MAX, i32::MAX - 719_468, i32::MAX - 719_469, 0] {
        dates.push(Cell::Date32(days)).unwrap();
    }
    assert_eq!(dates.render(0).as_deref(), Some("date32(2147483647)"));
    assert_eq!(dates.render(1).as_deref(), Some("5879610-09-09"));
    assert_eq!(dates.render(2).as_deref(), Some("5879610-09-08"));
    assert_eq!(dates.render(3).as_deref(), Some("1970-01-01"));
    let mut times = ColumnData::new(ColumnType::Time32);
    for seconds in [-1, i32::MIN, 0, 86_399, 86_400, 90_000, i32::MAX] {
        times.push(Cell::Time32(seconds)).unwrap();
    }
    assert_eq!(times.render(0).as_deref(), Some("time32(-1)"));
    assert_eq!(times.render(1).as_deref(), Some("time32(-2147483648)"));
    assert_eq!(times.render(2).as_deref(), Some("00:00:00"));
    assert_eq!(times.render(3).as_deref(), Some("23:59:59"));
    assert_eq!(times.render(4).as_deref(), Some("time32(86400)"));
    assert_eq!(times.render(5).as_deref(), Some("time32(90000)"));
    assert_eq!(times.render(6).as_deref(), Some("time32(2147483647)"));
}

#[test]
fn a_refused_text_value_is_quoted_and_cut_at_32_bytes() {
    let mut column = ColumnData::new(ColumnType::Date32);
    let long = [b'x'; 40];
    assert_eq!(
        column.push(Cell::Binary(&long)).unwrap_err().to_string(),
        format!(
            "a date32 column cannot hold a binary value (\"{}\"...)",
            "x".repeat(32)
        )
    );
}

#[test]
fn a_refused_text_value_escapes_invalid_bytes_and_cuts_on_a_character() {
    let mut column = ColumnData::new(ColumnType::Date32);
    assert_eq!(
        column
            .push(Cell::Binary(b"a\xE9\"b"))
            .unwrap_err()
            .to_string(),
        "a date32 column cannot hold a binary value (\"a\\xE9\\\"b\")"
    );
    let mut text = vec![b'x'; 31];
    text.extend_from_slice("\u{e9}tail".as_bytes());
    assert_eq!(
        column.push(Cell::Binary(&text)).unwrap_err().to_string(),
        format!(
            "a date32 column cannot hold a binary value (\"{}\"...)",
            "x".repeat(31)
        )
    );
    let mut exact = vec![b'x'; 30];
    exact.extend_from_slice("\u{e9}tail".as_bytes());
    assert_eq!(
        column.push(Cell::Binary(&exact)).unwrap_err().to_string(),
        format!(
            "a date32 column cannot hold a binary value (\"{}\u{e9}\"...)",
            "x".repeat(30)
        )
    );
}

#[test]
fn a_refused_run_of_stray_continuation_bytes_keeps_its_cut_at_32_bytes() {
    let mut column = ColumnData::new(ColumnType::Date32);
    assert_eq!(
        column
            .push(Cell::Binary(&[0x80; 40]))
            .unwrap_err()
            .to_string(),
        format!(
            "a date32 column cannot hold a binary value (\"{}\"...)",
            "\\x80".repeat(32)
        )
    );
}

#[test]
fn a_cell_of_another_type_is_refused_and_nothing_is_appended() {
    let mut column = ColumnData::new(ColumnType::Date32);
    assert_eq!(
        column.push(Cell::Int64(3)),
        Err(CellError::TypeMismatch {
            column: ColumnType::Date32.into(),
            cell: "int64",
            value: "3".into()
        })
    );
    assert!(column.is_empty());
}

#[test]
fn cell_errors_display_the_column_and_the_cell() {
    assert_eq!(
        CellError::TypeMismatch {
            column: ColumnType::Date32.into(),
            cell: "int64",
            value: "3".into()
        }
        .to_string(),
        "a date32 column cannot hold an int64 value (3)"
    );
    assert_eq!(
        CellError::TypeMismatch {
            column: ColumnType::Int64 { scale: 0 }.into(),
            cell: "date32",
            value: "-1".into()
        }
        .to_string(),
        "an int64 column cannot hold a date32 value (-1)"
    );
    assert_eq!(
        CellError::BinaryOverflow { bytes: 2147483650 }.to_string(),
        "a binary column holds at most 2147483647 bytes; this value would bring it to 2147483650"
    );
    assert_eq!(
        CellError::NotListed {
            texts: 2,
            value: "\"2200\"".into()
        }
        .to_string(),
        "a coded binary column holds only the 2 texts it lists, and \"2200\" is none of them; give one of its texts, or build the table with a binary column"
    );
}

#[test]
fn a_row_is_appended_whole_or_not_at_all() {
    let mut table = Table::new(
        "t",
        [
            ("id".to_string(), ColumnType::Binary),
            ("amount".to_string(), ColumnType::Int64 { scale: 0 }),
        ],
    );
    table
        .push_row(&[Cell::Binary(b"A"), Cell::Int64(1)])
        .unwrap();
    let err = table
        .push_row(&[Cell::Binary(b"B"), Cell::Binary(b"x")])
        .unwrap_err();
    assert_eq!(
        err,
        RowError::Cell {
            table: "t".into(),
            column: "amount".into(),
            source: CellError::TypeMismatch {
                column: ColumnType::Int64 { scale: 0 }.into(),
                cell: "binary",
                value: "\"x\"".into()
            }
        }
    );
    assert_eq!(
        table.push_row(&[Cell::Null]),
        Err(RowError::Arity {
            table: "t".into(),
            expected: 2,
            found: 1
        })
    );
    assert_eq!(table.len(), 1);
    for (_, column) in table.columns() {
        assert_eq!(column.len(), 1);
    }
    assert_eq!(table.column("id").unwrap().get(0), Some(Cell::Binary(b"A")));
    assert_eq!(table.column("missing"), None);
}

#[test]
fn row_errors_display_the_table_and_the_column() {
    let arity = RowError::Arity {
        table: "claims".into(),
        expected: 5,
        found: 4,
    };
    assert_eq!(
        arity.to_string(),
        "table \"claims\" has 5 columns; the row has 4 cells"
    );
    assert!(std::error::Error::source(&arity).is_none());
    let cell = RowError::Cell {
        table: "claims".into(),
        column: "charge".into(),
        source: CellError::TypeMismatch {
            column: ColumnType::Decimal128 {
                precision: 38,
                scale: 2,
            }
            .into(),
            cell: "binary",
            value: "\"ab\"".into(),
        },
    };
    assert_eq!(
        cell.to_string(),
        "table \"claims\" column \"charge\": a decimal128(38, 2) column cannot hold a binary value (\"ab\")"
    );
    assert!(std::error::Error::source(&cell).is_none());
}

#[test]
fn a_table_renders_its_title_header_and_rows() {
    let mut claims = Table::new(
        "claims",
        [
            ("id".to_string(), ColumnType::Binary),
            (
                "charge".to_string(),
                ColumnType::Decimal128 {
                    precision: 38,
                    scale: 2,
                },
            ),
        ],
    );
    claims
        .push_row(&[Cell::Binary(b"A1"), Cell::Decimal128(-1250)])
        .unwrap();
    claims.push_row(&[Cell::Null, Cell::Null]).unwrap();
    assert_eq!(claims.header(), "id: binary | charge: decimal128(38, 2)");
    assert_eq!(claims.render_row(0).as_deref(), Some("A1 | -12.50"));
    assert_eq!(claims.render_row(1).as_deref(), Some("∅ | ∅"));
    assert_eq!(claims.render_row(2), None);
    assert_eq!(
        claims.to_string(),
        "## claims (rows: 2)\nid: binary | charge: decimal128(38, 2)\nA1 | -12.50\n∅ | ∅\n\n"
    );
    let empty = Table::new("adjustments", [("n".to_string(), ColumnType::Date32)]);
    assert_eq!(empty.render_row(0), None);
    assert_eq!(
        Tables::new(vec![empty, claims]).to_string(),
        "## adjustments (rows: 0)\nn: date32\n\n\
         ## claims (rows: 2)\nid: binary | charge: decimal128(38, 2)\nA1 | -12.50\n∅ | ∅\n\n"
    );
    assert_eq!(Tables::default().to_string(), "");
}

#[test]
fn taking_rows_leaves_an_empty_table_with_the_same_columns() {
    let mut table = Table::new("t", [("n".to_string(), ColumnType::Int64 { scale: 2 })]);
    table.push_row(&[Cell::Int64(7)]).unwrap();
    let taken = table.take_rows();
    assert_eq!(taken.len(), 1);
    assert_eq!(taken.column("n").unwrap().get(0), Some(Cell::Int64(7)));
    assert!(table.is_empty());
    assert_eq!(
        table.column("n").unwrap().kind(),
        ColumnType::Int64 { scale: 2 }
    );
}

#[test]
fn tables_keep_the_order_given() {
    let tables = Tables::new(vec![Table::new("services", []), Table::new("claims", [])]);
    let names: Vec<&str> = tables.iter().map(Table::name).collect();
    assert_eq!(names, vec!["services", "claims"]);
    assert_eq!(tables.get("services").map(Table::name), Some("services"));
    assert_eq!(tables.len(), 2);
    let sorted = Tables::new(vec![Table::new("claims", []), Table::new("services", [])]);
    assert_ne!(tables, sorted);
}

proptest! {
    #[test]
    fn rows_read_back_with_their_validity(
        rows in proptest::collection::vec(
            (
                proptest::option::of(proptest::collection::vec(any::<u8>(), 0..8)),
                proptest::option::of(any::<i64>()),
                proptest::option::of(any::<i128>()),
                proptest::option::of(any::<i32>()),
            ),
            0..40,
        )
    ) {
        let mut table = Table::new(
            "t",
            [
                ("b".to_string(), ColumnType::Binary),
                ("n".to_string(), ColumnType::Int64 { scale: 0 }),
                ("r".to_string(), ColumnType::Decimal128 { precision: 38, scale: 2 }),
                ("d".to_string(), ColumnType::Date32),
                ("t".to_string(), ColumnType::Time32),
            ],
        );
        for (b, n, r, d) in &rows {
            let cells = [
                b.as_deref().map_or(Cell::Null, Cell::Binary),
                n.map_or(Cell::Null, Cell::Int64),
                r.map_or(Cell::Null, Cell::Decimal128),
                d.map_or(Cell::Null, Cell::Date32),
                d.map_or(Cell::Null, Cell::Time32),
            ];
            prop_assert!(table.push_row(&cells).is_ok());
        }
        prop_assert_eq!(table.len(), rows.len());
        for (i, (b, n, r, d)) in rows.iter().enumerate() {
            let cell = |name: &str| table.column(name).and_then(|column| column.get(i));
            prop_assert_eq!(cell("b"), Some(b.as_deref().map_or(Cell::Null, Cell::Binary)));
            prop_assert_eq!(cell("n"), Some(n.map_or(Cell::Null, Cell::Int64)));
            prop_assert_eq!(cell("r"), Some(r.map_or(Cell::Null, Cell::Decimal128)));
            prop_assert_eq!(cell("d"), Some(d.map_or(Cell::Null, Cell::Date32)));
            prop_assert_eq!(cell("t"), Some(d.map_or(Cell::Null, Cell::Time32)));
            prop_assert_eq!(
                table.column("b").and_then(|column| column.validity().get(i)),
                Some(b.is_some())
            );
        }
        for (_, column) in table.columns() {
            prop_assert_eq!(column.len(), rows.len());
            prop_assert_eq!(column.validity().as_bytes().len(), rows.len().div_ceil(8));
        }
    }
}

#[test]
fn removing_a_table_moves_it_out_and_keeps_the_others_in_order() {
    let mut tables = Tables::new(vec![
        Table::new("services", []),
        Table::new("claims", []),
        Table::new("payments", []),
    ]);
    assert_eq!(
        tables.remove("payments").map(|t| t.name().to_owned()),
        Some("payments".into())
    );
    assert_eq!(tables.remove("payments"), None);
    let names: Vec<&str> = tables.iter().map(Table::name).collect();
    assert_eq!(names, vec!["services", "claims"]);
}

/// A table of a coded column over `head` and `claim`, and an integer column.
fn coded_table() -> Table {
    let texts: std::sync::Arc<[Box<[u8]>]> = [&b"head"[..], b"claim"]
        .into_iter()
        .map(Box::from)
        .collect();
    Table::with_columns(
        "t",
        [
            ("loop".to_string(), ColumnData::coded(texts)),
            (
                "n".to_string(),
                ColumnData::new(ColumnType::Int64 { scale: 0 }),
            ),
        ],
    )
}

#[test]
fn a_coded_column_reads_its_texts_as_binary_and_keeps_them_when_drained() {
    let mut table = coded_table();
    table
        .push_coded(&[Coded::Code(1), Coded::Int64(7)])
        .unwrap();
    table.push_coded(&[Coded::Null, Coded::Int64(8)]).unwrap();
    table
        .push_row(&[Cell::Binary(b"head"), Cell::Null])
        .unwrap();
    let loops = table.column("loop").unwrap();
    assert_eq!(loops.kind(), ColumnType::Binary);
    assert_eq!(
        (0..3).map(|row| loops.get(row)).collect::<Vec<_>>(),
        [
            Some(Cell::Binary(b"claim")),
            Some(Cell::Null),
            Some(Cell::Binary(b"head"))
        ]
    );
    let drained = table.take_rows();
    assert_eq!(drained.len(), 3);
    table
        .push_coded(&[Coded::Code(0), Coded::Int64(9)])
        .unwrap();
    assert_eq!(table.render_row(0).as_deref(), Some("head | 9"));
}

#[test]
fn a_coded_row_that_does_not_fit_appends_nothing() {
    let mut table = coded_table();
    let refused = table
        .push_coded(&[Coded::Code(2), Coded::Int64(1)])
        .unwrap_err();
    assert_eq!(
        refused.to_string(),
        "table \"t\" column \"loop\": a coded binary column holds only the 2 texts it lists, and code 2 is none of them; give one of its texts, or build the table with a binary column"
    );
    assert!(
        table
            .push_coded(&[Coded::Int64(1), Coded::Int64(1)])
            .is_err()
    );
    assert!(table.push_coded(&[Coded::Code(0)]).is_err());
    let unlisted = table
        .push_row(&[Cell::Binary(b"2200"), Cell::Null])
        .unwrap_err();
    assert!(matches!(
        unlisted,
        RowError::Cell {
            source: CellError::NotListed { texts: 2, .. },
            ..
        }
    ));
    assert!(table.is_empty());
    assert!(table.columns().iter().all(|(_, data)| data.is_empty()));
}

#[test]
fn a_row_of_cells_with_one_coded_value_is_appended_whole_or_not_at_all() {
    let mut table = coded_table();
    table
        .push_row_with(&[Cell::Int64(7)], 0, Coded::Code(1))
        .unwrap();
    assert_eq!(table.render_row(0).as_deref(), Some("claim | 7"));
    let unlisted = table
        .push_row_with(&[Cell::Int64(8)], 0, Coded::Code(2))
        .unwrap_err();
    assert!(matches!(
        unlisted,
        RowError::Cell {
            source: CellError::NotListed { texts: 2, .. },
            ..
        }
    ));
    let mistyped = table
        .push_row_with(&[Cell::Binary(b"x")], 0, Coded::Code(0))
        .unwrap_err();
    assert!(matches!(mistyped, RowError::Cell { ref column, .. } if column == "n"));
    let past = table
        .push_row_with(&[Cell::Null], 2, Coded::Null)
        .unwrap_err();
    assert_eq!(
        past.to_string(),
        "table \"t\" has 2 columns; no column is at 0-based position 2"
    );
    assert!(std::error::Error::source(&past).is_none());
    assert_eq!(table.len(), 1);
    assert!(table.columns().iter().all(|(_, data)| data.len() == 1));
}

#[test]
fn a_coded_column_equals_a_binary_column_with_the_same_rows() {
    let mut coded = coded_table();
    coded
        .push_coded(&[Coded::Code(1), Coded::Int64(7)])
        .unwrap();
    coded.push_coded(&[Coded::Null, Coded::Int64(8)]).unwrap();
    let mut binary = Table::new(
        "t",
        [
            ("loop".to_string(), ColumnType::Binary),
            ("n".to_string(), ColumnType::Int64 { scale: 0 }),
        ],
    );
    binary
        .push_row(&[Cell::Binary(b"claim"), Cell::Int64(7)])
        .unwrap();
    binary.push_row(&[Cell::Null, Cell::Int64(8)]).unwrap();
    assert_eq!(coded, binary);
    binary
        .push_row(&[Cell::Binary(b"head"), Cell::Int64(9)])
        .unwrap();
    coded
        .push_coded(&[Coded::Code(1), Coded::Int64(9)])
        .unwrap();
    assert_ne!(coded, binary, "row 2 holds claim, not head");
}

#[test]
fn a_coded_column_spells_out_as_the_binary_column_of_its_texts() {
    let mut table = coded_table();
    table
        .push_coded(&[Coded::Code(1), Coded::Int64(7)])
        .unwrap();
    table.push_coded(&[Coded::Null, Coded::Int64(8)]).unwrap();
    let before: Vec<String> = (0..2).filter_map(|row| table.render_row(row)).collect();
    table.spell_out().unwrap();
    let loops = table.column("loop").unwrap();
    assert_eq!(
        loops.column(),
        &Column::Binary {
            offsets: vec![0, 5, 5],
            data: b"claim".to_vec()
        }
    );
    assert_eq!(loops.null_count(), 1);
    let after: Vec<String> = (0..2).filter_map(|row| table.render_row(row)).collect();
    assert_eq!(after, before);
    let numbers = table.column("n").unwrap();
    assert_eq!(
        numbers.spelled(),
        Ok(None),
        "only a coded column is spelled"
    );
}

#[test]
fn tables_spell_out_the_coded_columns_of_each_table() {
    let mut table = coded_table();
    table
        .push_coded(&[Coded::Code(1), Coded::Int64(7)])
        .unwrap();
    let mut spelled = table.clone();
    spelled.spell_out().unwrap();
    let mut tables = Tables::new(vec![table.clone(), table]);
    tables.spell_out().unwrap();
    let each: Vec<&Column> = tables
        .iter()
        .map(|t| t.column("loop").unwrap().column())
        .collect();
    let expected = spelled.column("loop").unwrap().column();
    assert_eq!(each, [expected, expected]);
}

/// The capacity of an `Int64` column's values.
fn int_capacity(table: &Table) -> usize {
    match table.columns()[0].1.column() {
        Column::Int64 { values, .. } => values.capacity(),
        _ => 0,
    }
}

/// Fills `table` up to `rows` rows, drains them, then appends one row and
/// returns the capacity that row found.
fn drain_then_refill(table: &mut Table, rows: usize) -> usize {
    while table.len() < rows {
        table.push_row(&[Cell::Int64(1)]).unwrap();
    }
    assert_eq!(table.take_rows().len(), rows);
    assert_eq!(int_capacity(table), 0, "no room is held until a row comes");
    table.push_row(&[Cell::Int64(7)]).unwrap();
    int_capacity(table)
}

#[test]
fn a_drained_table_makes_room_for_the_smaller_of_its_last_two_drains() {
    let mut table = Table::new("t", [("n".to_string(), ColumnType::Int64 { scale: 0 })]);
    drain_then_refill(&mut table, 100);
    assert_eq!(table.render_row(0).as_deref(), Some("7"));
    assert!(
        drain_then_refill(&mut table, 100) >= 100,
        "two drains of 100"
    );
    let after_large = drain_then_refill(&mut table, 1000);
    assert!(
        (100..1000).contains(&after_large),
        "one large drain reserves the drain before it: {after_large}"
    );
    let after_small = drain_then_refill(&mut table, 10);
    assert!(
        after_small < 100,
        "a small drain after a large one: {after_small}"
    );
    table.take_rows();
    assert_eq!(
        table,
        Table::new("t", [("n".to_string(), ColumnType::Int64 { scale: 0 })])
    );
}
