//! Masked projections of every fixture and sample, each under the built-in
//! spec it selects: the same tables, columns and rows as without a mask, the
//! columns the spec does not flag unchanged, the flagged ones deterministic
//! per key, and no original value of a flagged column left in any cell or
//! diagnostic text. Every table of the 837P fixtures, the automatic ones
//! included, keeps its identity masked, and a masked automatic column is a
//! token or empty.

mod common;

use oxedi_core::spec_load::derivation;
use std::collections::{BTreeSet, HashMap};

use oxedi_core::api::{
    BatchBy, Batches, ColumnState, DelimiterChoice, MaskedAs, ReadOptions, Reading, SpecChoice,
    classification, read_with,
};
use oxedi_core::value::{date_display, days_from_civil};
use oxedi_core::{
    column::{Cell, Table, Tables},
    diagnostic::Diagnostic,
    document::Document,
    mask::Mask,
    process::Processor,
    spec::{
        ColumnSource, PARTIES_TABLE, PARTY_IDS_TABLE, Spec, TableDef, TableKind, TableSet,
        table_schema,
    },
    spec_load::Builtin,
    vocabulary::{DateMode, Phi},
};

const KEY: &[u8] = b"oxedi-test-key-0";
const OTHER_KEY: &[u8] = b"oxedi-test-key-1";

/// January 1 of the year of `days`, read from the date's `CCYY-MM-DD` form;
/// `None` for a day outside the years 1..=9999.
fn year_start(days: i32) -> Option<i32> {
    let year = date_display(days).get(..4)?.parse().ok()?;
    days_from_civil(year, 1, 1)
}

/// Every file with its bytes, its spec, and its unmasked and masked runs.
fn runs(
    dates: DateMode,
    mut check: impl FnMut(&str, &Spec, (&Tables, &[Diagnostic]), (&Tables, &[Diagnostic])),
) {
    let (five, four) = common::builtins();
    let mask = Mask::new(KEY, dates).unwrap();
    for (name, bytes, delims) in common::all_files() {
        let spec = common::select(&five, &four, &bytes, delims);
        let document = Document::with_delimiters(&bytes[..], delims).unwrap();
        let (plain, plain_diagnostics) = Processor::run(spec, &document, None);
        let (masked, masked_diagnostics) = Processor::run(spec, &document, Some(&mask));
        check(
            &name,
            spec,
            (&plain, &plain_diagnostics),
            (&masked, &masked_diagnostics),
        );
    }
}

/// Every 837P fixture with its spec and its unmasked and masked runs of
/// every table, the automatic ones included.
fn runs_837p(
    dates: DateMode,
    mut check: impl FnMut(&str, &Spec, (&Tables, &[Diagnostic]), (&Tables, &[Diagnostic])),
) {
    let mask = Mask::new(KEY, dates).unwrap();
    for (name, bytes, delims) in common::fixtures_837p_all() {
        let spec = common::builtin_837p(name, &bytes, delims);
        let document = Document::with_delimiters(&bytes[..], delims).unwrap();
        let run = |mask| Processor::run_with(spec, &document, mask, TableSet::All, derivation());
        let ((plain, plain_d), (masked, masked_d)) =
            (run(None).unwrap(), run(Some(&mask)).unwrap());
        check(name, spec, (&plain, &plain_d), (&masked, &masked_d));
    }
}

/// The kind of patient data each column of `table` holds, by column name.
fn flag(spec: &Spec, table: &Table, column: &str) -> Option<Phi> {
    let every = spec.tables_of(TableSet::All).unwrap();
    let def = every.iter().find(|def| def.name == table.name())?;
    let index = def.columns.iter().position(|(name, _)| name == column)?;
    def.phi(index)
}

#[test]
fn a_mask_keeps_the_shape_and_every_column_it_does_not_flag() {
    runs(
        DateMode::Year,
        |name, spec, (plain, plain_d), (masked, masked_d)| {
            assert_eq!(plain.len(), masked.len(), "{name}");
            for (before, after) in plain.iter().zip(masked) {
                assert_eq!(before.name(), after.name(), "{name}");
                assert_eq!(before.len(), after.len(), "{name} {}", before.name());
                let kinds = |table: &Table| -> Vec<String> {
                    table
                        .columns()
                        .iter()
                        .map(|(column, data)| format!("{column}: {}", data.kind()))
                        .collect()
                };
                assert_eq!(kinds(before), kinds(after), "{name} {}", before.name());
                for ((column, was), (_, now)) in before.columns().iter().zip(after.columns()) {
                    for row in 0..before.len() {
                        let (was, now) = (was.get(row).unwrap(), now.get(row).unwrap());
                        let at = format!("{name} {}.{column} row {row}", before.name());
                        match (flag(spec, before, column), was) {
                            (None, _) => assert_eq!(was, now, "{at}"),
                            (Some(_), Cell::Null) => assert_eq!(now, Cell::Null, "{at}"),
                            (Some(_), Cell::Binary(b"")) => {
                                assert_eq!(now, Cell::Binary(b""), "{at}")
                            }
                            (Some(Phi::Name | Phi::Id), Cell::Binary(_)) => {
                                let Cell::Binary(token) = now else {
                                    panic!("{at}: {now:?}")
                                };
                                assert_eq!(token.len(), 16, "{at}");
                                assert!(
                                    token
                                        .iter()
                                        .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()),
                                    "{at}"
                                );
                            }
                            (Some(Phi::Date), Cell::Date32(days)) => {
                                assert_eq!(now, Cell::Date32(year_start(days).unwrap()), "{at}");
                            }
                            (Some(kind), other) => panic!("{at}: {kind:?} column holds {other:?}"),
                        }
                    }
                }
            }
            assert_eq!(plain_d.len(), masked_d.len(), "{name}");
            for (before, after) in plain_d.iter().zip(masked_d) {
                assert_eq!(
                    (
                        &before.rule,
                        before.segment,
                        before.element,
                        before.component,
                        &before.path
                    ),
                    (
                        &after.rule,
                        after.segment,
                        after.element,
                        after.component,
                        &after.path
                    ),
                    "{name}: only the datum may change"
                );
            }
        },
    );
}

/// Loop names and ordinals are not patient data: under a mask, the `edges`
/// table and, in every table, `row`, `segment` and each reference to a
/// parent read as without one. The 835 files are covered by
/// [`a_mask_keeps_the_shape_and_every_column_it_does_not_flag`], which
/// compares every column the spec does not flag; this runs the 837P fixtures.
#[test]
fn a_mask_leaves_edges_and_identity_as_read() {
    let mask = Mask::new(KEY, DateMode::Year).unwrap();
    for (name, bytes, delims) in common::fixtures_837p_all() {
        let spec = common::builtin_837p(name, &bytes, delims);
        let document = Document::with_delimiters(&bytes[..], delims).unwrap();
        let (plain, _) =
            Processor::run_with(spec, &document, None, TableSet::All, derivation()).unwrap();
        let (masked, _) =
            Processor::run_with(spec, &document, Some(&mask), TableSet::All, derivation()).unwrap();
        let edges = common::edges(&plain);
        assert!(!edges.is_empty(), "{name}: edges to compare");
        assert_eq!(common::edges(&masked), edges, "{name}");
        let every = spec.tables_of(TableSet::All).unwrap();
        for schema in every.iter().map(|table| table_schema(spec, table)) {
            let (before, after) = (named(&plain, &schema.name), named(&masked, &schema.name));
            let identity = schema.columns.iter().filter(|column| {
                column.parent.is_some() || column.name == "row" || column.name == "segment"
            });
            for column in identity {
                for row in 0..before.len() {
                    assert_eq!(
                        cell_at(before, &column.name, row),
                        cell_at(after, &column.name, row),
                        "{name} {}.{} row {row}",
                        schema.name,
                        column.name
                    );
                }
            }
        }
    }
}

/// What `run` gives for the 837P fixture `name`, its built-in spec and its
/// document.
fn with_837p<T>(name: &str, run: impl FnOnce(&Spec, &Document<'_>) -> T) -> T {
    let bytes = common::load_fixture_837p(name);
    let delims = oxedi_core::delimiters::Delimiters::from_isa(&bytes).unwrap();
    let spec = common::builtin_837p(name, &bytes, delims);
    let document = Document::with_delimiters(&bytes[..], delims).unwrap();
    run(spec, &document)
}

#[test]
fn a_masked_automatic_column_is_a_token_or_empty() {
    let mask = Mask::new(KEY, DateMode::Year).unwrap();
    let (masked, _) = with_837p("two_subscribers.837", |spec, document| {
        Processor::run_with(spec, document, Some(&mask), TableSet::All, derivation()).unwrap()
    });
    let cells = |table: &str, column: &str| {
        let data = named(&masked, table).column(column).unwrap();
        (0..data.len())
            .map(|row| data.render(row).unwrap())
            .collect::<Vec<_>>()
    };
    let token = |value: &[u8]| String::from_utf8(mask.text(Phi::Name, value).to_vec()).unwrap();
    assert_eq!(
        cells("2000B", "subscriber_name_nm103"),
        [token(b"TESTPERSON"), token(b"SAMPLEPERSON")]
    );
    assert_eq!(cells("2300", "claim_information_clm02"), ["∅"; 3]);
}

#[test]
fn the_837p_parties_hide_the_subscriber_and_keep_the_billing_provider() {
    let mask = Mask::new(KEY, DateMode::Year).unwrap();
    let (plain, masked) = with_837p("patient_claims.837", |spec, document| {
        let run = |mask| Processor::run_tables(spec, document, &["parties"], mask, derivation());
        (run(None).unwrap(), run(Some(&mask)).unwrap())
    });
    let (plain, masked) = (named(&plain, "parties"), named(&masked, "parties"));
    let role = |row| cell_at(masked, "role", row);
    let rows_of = |roles: &[&[u8]]| -> Vec<usize> {
        let held = |row| {
            roles
                .iter()
                .any(|&name| role(row) == Some(Cell::Binary(name)))
        };
        (0..masked.len()).filter(|&row| held(row)).collect()
    };
    let provider = rows_of(&[b"billing_provider"]);
    let name = cell_at(masked, "name", provider[0]);
    assert_eq!(name, Some(Cell::Binary(b"EXAMPLE FAMILY CLINIC")));
    let patients = rows_of(&[b"insured", b"patient"]);
    assert_eq!(patients.len(), 3);
    for row in patients {
        for column in ["name", "first_name", "id"] {
            let Some(Cell::Binary(value)) = cell_at(plain, column, row) else {
                continue;
            };
            let Some(Cell::Binary(token)) = cell_at(masked, column, row) else {
                panic!("row {row} {column}: no token");
            };
            assert_ne!(token, value, "row {row} {column}");
            assert!(
                is_token(std::str::from_utf8(token).unwrap()),
                "row {row} {column}"
            );
        }
    }
}

#[test]
fn the_837p_automatic_tables_and_parties_agree_on_a_masked_name() {
    let mask = Mask::new(KEY, DateMode::Year).unwrap();
    let (plain, masked) = with_837p("patient_claims.837", |spec, document| {
        let run = |mask| Processor::run_with(spec, document, mask, TableSet::All, derivation());
        (run(None).unwrap().0, run(Some(&mask)).unwrap().0)
    });
    let pairs = |table: &str, column: &str| -> Vec<(String, String)> {
        let rows = 0..named(&plain, table).len();
        let cell = |tables: &Tables, row| rendered(tables, table, column, row).unwrap();
        rows.map(|row| (cell(&plain, row), cell(&masked, row)))
            .collect()
    };
    let parties = pairs("parties", "name");
    let subscribers = pairs("2000B", "subscriber_name_nm103");
    assert!(!subscribers.is_empty());
    for (value, token) in &subscribers {
        assert!(is_token(token), "{value}: {token}");
        assert!(
            parties.contains(&(value.clone(), token.clone())),
            "{value}: {token}"
        );
    }
}

#[test]
fn a_masked_837p_hides_a_subscribers_ids_segment() {
    // The subscriber's SSN in its ids segment, the last of its name loop.
    let bytes = common::load_fixture_837p("patient_claims.837");
    let bytes = common::inserted(bytes, b"NM1*PR", b"REF*SY*123456789~");
    let delims = oxedi_core::delimiters::Delimiters::from_isa(&bytes).unwrap();
    let spec = common::builtin_837p("patient_claims.837", &bytes, delims);
    let document = Document::with_delimiters(&bytes[..], delims).unwrap();
    let mask = Mask::new(KEY, DateMode::Year).unwrap();
    let names = ["parties", "party_ids"];
    let tables = Processor::run_tables(spec, &document, &names, Some(&mask), derivation());
    let tables = tables.unwrap();
    let cell = |table, column, row| rendered(&tables, table, column, row).unwrap_or_default();
    let key = |table, row| ["loop", "row", "function"].map(|at| cell(table, at, row));
    let patients: Vec<_> = (0..named(&tables, "parties").len())
        .filter(|&row| ["insured", "patient"].contains(&cell("parties", "role", row).as_str()))
        .map(|row| key("parties", row))
        .collect();
    let held: Vec<_> = (0..named(&tables, "party_ids").len())
        .filter(|&row| patients.contains(&key("party_ids", row)))
        .map(|row| ["id_qualifier", "id"].map(|at| cell("party_ids", at, row)))
        .collect();
    let ssn = held.iter().any(|[qualifier, _]| qualifier == "SY");
    assert!(ssn && held.iter().all(|[_, id]| is_token(id)), "{held:?}");
}

#[test]
fn masked_cells_depend_on_the_key_only() {
    let (five, four) = common::builtins();
    let mask = Mask::new(KEY, DateMode::Shift).unwrap();
    let other = Mask::new(OTHER_KEY, DateMode::Shift).unwrap();
    for (name, bytes, delims) in common::all_files() {
        let spec = common::select(&five, &four, &bytes, delims);
        let document = Document::with_delimiters(&bytes[..], delims).unwrap();
        let once = Processor::run(spec, &document, Some(&mask));
        let again = Processor::run(spec, &document, Some(&mask));
        assert_eq!(once, again, "{name}: the same key gives the same output");
        let (elsewhere, _) = Processor::run(spec, &document, Some(&other));
        for (table, changed) in once.0.iter().zip(&elsewhere) {
            for ((column, a), (_, b)) in table.columns().iter().zip(changed.columns()) {
                if !matches!(flag(spec, table, column), Some(Phi::Name | Phi::Id)) {
                    continue;
                }
                for row in 0..table.len() {
                    if let Some(Cell::Binary(value)) = a.get(row)
                        && !value.is_empty()
                    {
                        assert_ne!(
                            a.get(row),
                            b.get(row),
                            "{name} {}.{column} row {row}: another key gives another token",
                            table.name()
                        );
                    }
                }
            }
        }
    }
}

/// An original value of a flagged column, as the file writes it, and the
/// first place it was read at.
struct Original {
    kind: Phi,
    text: String,
    table: String,
    column: String,
    row: usize,
}

/// Every non-empty value of a flagged column, as the file writes it: text as
/// is, dates as `CCYYMMDD`, and dates also as tables render them unless
/// masking leaves them unchanged (already January 1). A value read at
/// several places is listed once, at the first.
fn originals(spec: &Spec, plain: &Tables) -> Vec<Original> {
    let mut found = Vec::new();
    for table in plain {
        for (column, data) in table.columns() {
            let Some(kind) = flag(spec, table, column) else {
                continue;
            };
            let mut push = |text: String, row: usize| {
                found.push(Original {
                    kind,
                    text,
                    table: table.name().to_string(),
                    column: column.to_string(),
                    row,
                });
            };
            for row in 0..table.len() {
                match data.get(row) {
                    Some(Cell::Binary(value)) if !value.is_empty() => {
                        push(String::from_utf8_lossy(value).into_owned(), row);
                    }
                    Some(Cell::Date32(days)) => {
                        let rendered = data.render(row).unwrap();
                        push(rendered.replace('-', ""), row);
                        if year_start(days) != Some(days) {
                            push(rendered, row);
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    found.sort_by(|a, b| a.text.cmp(&b.text));
    found.dedup_by(|later, first| later.kind == first.kind && later.text == first.text);
    found
}

/// Whether `text` is a token: 16 lowercase hex characters.
fn is_token(text: &str) -> bool {
    text.len() == 16
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// A place whose values equal values of a flagged column in the data itself:
/// the cell is not masked and reads the same without a mask, so the masking
/// did not put it there. It names the file, the table and column of the
/// originals, and the table and column of the cell.
struct Coincidence {
    file: &'static str,
    original: (&'static str, &'static str),
    cell: (&'static str, &'static str),
    rows: usize,
    values: usize,
    reason: &'static str,
}

/// The known coincidences of the anonymized files. Every other original is
/// searched in every cell it can leak into, and a cell of these columns
/// counts only when it reads the same as in the unmasked output. A test fails
/// when an entry occurs in more or fewer rows than `rows`, or with more or
/// fewer distinct cell texts than `values`, so the list can neither outlive
/// the data it describes nor cover a new copy of patient data.
const COINCIDENCES: &[Coincidence] = &[
    Coincidence {
        file: "united_healthcare_legacy_sample.txt",
        original: ("claims", "patient_id"),
        cell: ("payments", "payer_identifier"),
        rows: 1,
        values: 1,
        reason: "a nine-digit patient id is a prefix of the ten-digit payer identifier",
    },
    Coincidence {
        file: "edi835_test_eyemed.RMT",
        original: ("claims", "patient_last_name"),
        cell: ("claims", "rendering_provider_name"),
        rows: 1,
        values: 1,
        reason: "a rendering provider is named like a patient",
    },
    Coincidence {
        file: "edi835_test_united.rmt",
        original: ("claims", "patient_last_name"),
        cell: ("claims", "rendering_provider_name"),
        rows: 1332,
        values: 30,
        reason: "rendering providers are named like patients",
    },
    Coincidence {
        file: "united_healthcare_legacy_sample.txt",
        original: ("payments", "trace_number"),
        cell: ("payments", "payer_identifier"),
        rows: 1,
        values: 1,
        reason: "the fixture writes the same placeholder in TRN02 and TRN03",
    },
    same_city("balanced_4010_sample.txt"),
    same_city("balanced_5010_sample.txt"),
    same_city("edge_cases_4010_sample.txt"),
    same_city("edge_cases_5010_sample.txt"),
    same_city("masked_findings_4010_sample.txt"),
    same_city("masked_findings_5010_sample.txt"),
    same_city("payer_technical_contact_4010_sample.txt"),
    Coincidence {
        file: "two_billing_providers.837",
        original: ("2320", "other_subscriber_name_nm104"),
        cell: ("2420F", "referring_provider_name_nm104"),
        rows: 1,
        values: 1,
        reason: "an other subscriber's first name is part of a referring provider's",
    },
];

/// The coincidence of a fixture whose payee and payer are in the same city.
const fn same_city(file: &'static str) -> Coincidence {
    Coincidence {
        file,
        original: ("payments", "payee_city"),
        cell: ("payments", "payer_city"),
        rows: 1,
        values: 1,
        reason: "the payee and the payer are in the same city",
    }
}

/// The shortest id searched in a cell of a column the spec does not flag.
const ID_MIN: usize = 6;

/// The shortest name searched in a cell of a column the spec does not flag.
const NAME_MIN: usize = 3;

/// A masked cell leaks an original of its own kind when it holds it; a
/// token is hex, so a short original made of hex digits can appear in one by
/// chance, and a token leaks only by being the original. A diagnostic's text
/// also holds positions and counts, so an original shorter than six bytes
/// leaks there only as a whole quoted datum.
///
/// Every cell of every table, flagged or not, of the 835 files and of the
/// 837P fixtures with their automatic tables, but `parties` and `party_ids`,
/// which decide by each row's codes, is scanned for an `id`
/// original of six or more characters and a `name` original of three or more
/// (a patient control number can ride in an unflagged column, such as a
/// provider adjustment reference): no cell contains it, but for the entries
/// of [`COINCIDENCES`]. A shorter `id` or `name` is checked against flagged
/// cells only, where its kind of data is. Dates are compared with flagged
/// cells when they reduce to the year, and by row in
/// [`shifted_dates_equal_their_own_date_plus_the_rows_offset`] when they shift.
#[test]
fn no_original_value_of_a_flagged_column_survives_masking() {
    let mut used = Used::new();
    for dates in [DateMode::Year, DateMode::Shift] {
        no_original_survives(dates, &mut used);
    }
    for (index, entry) in COINCIDENCES.iter().enumerate() {
        let rows: BTreeSet<usize> = used
            .iter()
            .filter(|(at, ..)| *at == index)
            .map(|(_, row, _)| *row)
            .collect();
        let values: BTreeSet<&str> = used
            .iter()
            .filter(|(at, ..)| *at == index)
            .map(|(.., cell)| cell.as_str())
            .collect();
        assert_eq!(
            (rows.len(), values.len()),
            (entry.rows, entry.values),
            "{}: {}.{} coincides with a cell of {}.{} in {} rows with {} distinct texts, \
             not {} rows with {} ({})",
            entry.file,
            entry.original.0,
            entry.original.1,
            entry.cell.0,
            entry.cell.1,
            rows.len(),
            values.len(),
            entry.rows,
            entry.values,
            entry.reason
        );
    }
}

/// Each entry of [`COINCIDENCES`] that occurs, with the row and text of its
/// cell.
type Used = BTreeSet<(usize, usize, String)>;

/// Whether `original` is searched in a cell of a column flagged `own` (`None`
/// when the column is not flagged), under `dates`.
fn searched(original: &Original, own: Option<Phi>, dates: DateMode) -> bool {
    let is_date = original.kind == Phi::Date;
    // A shifted date can land on the original date of another row.
    if is_date && dates == DateMode::Shift {
        return false;
    }
    match own {
        Some(own) => (own == Phi::Date) == is_date,
        None => match original.kind {
            Phi::Id => original.text.len() >= ID_MIN,
            Phi::Name => original.text.len() >= NAME_MIN,
            Phi::Date => false,
        },
    }
}

/// The originals searched in the cells of one class of column, by their
/// bytes, and the lengths those take. A cell holds an original exactly when
/// one of its windows of such a length is a key, so each cell costs one
/// lookup per window, however many originals there are.
struct Patterns<'o> {
    by_text: HashMap<&'o [u8], Vec<&'o Original>>,
    lengths: BTreeSet<usize>,
}

impl<'o> Patterns<'o> {
    fn new(originals: impl Iterator<Item = &'o Original>) -> Self {
        let mut by_text: HashMap<&[u8], Vec<&Original>> = HashMap::new();
        for original in originals {
            by_text
                .entry(original.text.as_bytes())
                .or_default()
                .push(original);
        }
        let lengths = by_text.keys().map(|text| text.len()).collect();
        Self { by_text, lengths }
    }

    /// Every original `cell` leaks: the one it equals when it is a token (a
    /// token matches only as a whole, since a short hex original can occur
    /// inside one by chance), else every one it contains. An original can come once per place it occurs at.
    /// Matching bytes finds what `str::contains` finds, as both sides are
    /// UTF-8 and a UTF-8 text inside another starts and ends on characters.
    fn leaked_by<'s>(&'s self, cell: &'s str) -> impl Iterator<Item = &'o Original> + 's {
        let bytes = cell.as_bytes();
        let token = is_token(cell);
        self.lengths
            .iter()
            .filter(move |&&length| (1..=bytes.len()).contains(&length))
            .filter(move |&&length| !token || length == bytes.len())
            .flat_map(move |&length| bytes.windows(length))
            .filter_map(|window| self.by_text.get(window))
            .flatten()
            .copied()
    }
}

/// The patterns of the three classes of column [`searched`] tells apart:
/// flagged as dates, flagged as names or ids, and not flagged.
struct Searches<'o> {
    dates: Patterns<'o>,
    texts: Patterns<'o>,
    unflagged: Patterns<'o>,
}

impl<'o> Searches<'o> {
    fn new(originals: &'o [Original], dates: DateMode) -> Self {
        let class = |own| {
            Patterns::new(
                originals
                    .iter()
                    .filter(move |original| searched(original, own, dates)),
            )
        };
        Self {
            dates: class(Some(Phi::Date)),
            texts: class(Some(Phi::Id)),
            unflagged: class(None),
        }
    }

    /// The patterns searched in a cell of a column flagged `own`; a name
    /// column and an id column search the same ones.
    fn of(&self, own: Option<Phi>) -> &Patterns<'o> {
        match own {
            Some(Phi::Date) => &self.dates,
            Some(Phi::Name | Phi::Id) => &self.texts,
            None => &self.unflagged,
        }
    }
}

/// Records the leak of `original` into the cell `cell` of `table`.`column`
/// at `row` when it is a known coincidence that reads the same without a
/// mask; fails otherwise.
fn record(name: &str, plain: &Tables, original: &Original, at: Place<'_>, used: &mut Used) {
    let (table, column, row, cell) = at;
    let known = COINCIDENCES.iter().position(|entry| {
        entry.file == name
            && entry.original == (&*original.table, &*original.column)
            && entry.cell == (table, column)
    });
    match known {
        Some(index) if rendered(plain, table, column, row).as_deref() == Some(cell) => {
            used.insert((index, row, cell.to_string()));
        }
        _ => panic!(
            "{name}: {:?} read at {}.{} row {} leaks in {table}.{column} row {row} cell {cell:?}",
            original.text, original.table, original.column, original.row
        ),
    }
}

/// A rendered cell: its table, column, row and text.
type Place<'a> = (&'a str, &'a str, usize, &'a str);

fn no_original_survives(dates: DateMode, used: &mut Used) {
    let mut check = |name: &str,
                     spec: &Spec,
                     (plain, _): (&Tables, &[Diagnostic]),
                     (masked, diagnostics): (&Tables, &[Diagnostic])| {
        let originals = originals(spec, plain);
        assert!(!originals.is_empty(), "{name} has patient data to mask");
        let mut cells = Vec::new();
        // `parties` and `party_ids` decide by each row's codes, which their
        // own tests pin; the cells searched here are the other tables'.
        let by_row = [PARTIES_TABLE, PARTY_IDS_TABLE];
        for table in masked
            .iter()
            .filter(|table| !by_row.contains(&table.name()))
        {
            for (column, data) in table.columns() {
                let kind = flag(spec, table, column);
                cells.extend((0..table.len()).filter_map(|row| {
                    Some((kind, data.render(row)?, table.name(), column.as_str(), row))
                }));
            }
        }
        let searches = Searches::new(&originals, dates);
        for (own, cell, table, column, row) in &cells {
            for original in searches.of(*own).leaked_by(cell) {
                record(name, plain, original, (table, column, *row, cell), used);
            }
        }
        let texts: Vec<String> = diagnostics.iter().map(ToString::to_string).collect();
        for original in &originals {
            let quoted = format!("{:?}", original.text);
            for text in &texts {
                let leaks = text.contains(&quoted)
                    || (original.text.len() >= 6 && text.contains(original.text.as_str()));
                assert!(!leaks, "{name}: {:?} leaks in {text:?}", original.text);
            }
        }
    };
    runs(dates, &mut check);
    runs_837p(dates, &mut check);
}

/// The text of the cell of `column` in `row` of the table `table`.
fn rendered(tables: &Tables, table: &str, column: &str, row: usize) -> Option<String> {
    named(tables, table)
        .columns()
        .iter()
        .find(|(name, _)| name == column)?
        .1
        .render(row)
}

/// The table named `name`.
fn named<'t>(tables: &'t Tables, name: &str) -> &'t Table {
    tables
        .iter()
        .find(|table| table.name() == name)
        .unwrap_or_else(|| panic!("no table {name}"))
}

/// The cell of `column` in `row` of `table`.
fn cell_at<'t>(table: &'t Table, column: &str, row: usize) -> Option<Cell<'t>> {
    table
        .columns()
        .iter()
        .find(|(name, _)| name == column)?
        .1
        .get(row)
}

/// The position of the row of `table` whose `row` is `number`. A table's
/// rows come in the order of their `row`, so a binary search finds it.
fn position_of(table: &Table, number: i64) -> Option<usize> {
    let row = |at| match cell_at(table, "row", at) {
        Some(Cell::Int64(value)) => value,
        _ => i64::MIN,
    };
    let (mut low, mut high) = (0, table.len());
    while low < high {
        let middle = low + (high - low) / 2;
        if row(middle) < number {
            low = middle + 1;
        } else {
            high = middle;
        }
    }
    (low < table.len() && row(low) == number).then_some(low)
}

/// The unmasked seed of `row` of the table `index` of the spec: its own seed
/// column, or that of the nearest table above it that has one, read at the
/// row whose `row` the reference column holds.
fn seed<'t>(spec: &Spec, plain: &'t Tables, index: usize, row: usize) -> Option<&'t [u8]> {
    let tables = spec.tables();
    let table = named(plain, &tables[index].name);
    let (owner, owner_row) = match tables[index].phi_seed() {
        Some(_) => (index, row),
        None => {
            let above = tables[index]
                .ancestors
                .iter()
                .rev()
                .copied()
                .find(|&above| tables[above].phi_seed().is_some())?;
            let Some(Cell::Int64(at)) = cell_at(table, &tables[above].reference, row) else {
                return None;
            };
            (above, position_of(named(plain, &tables[above].name), at)?)
        }
    };
    let column = &tables[owner].columns[tables[owner].phi_seed()?].0;
    match cell_at(named(plain, &tables[owner].name), column, owner_row)? {
        Cell::Binary(value) if !value.is_empty() => Some(value),
        _ => None,
    }
}

/// In `shift` mode every masked date of a flagged column is its unmasked date
/// plus the days its row's seed gives, never the unmasked date itself, or
/// January 1 of its year when the row has no seed.
#[test]
fn shifted_dates_equal_their_own_date_plus_the_rows_offset() {
    let mask = Mask::new(KEY, DateMode::Shift).unwrap();
    let mut seeded = 0;
    runs(DateMode::Shift, |name, spec, (plain, _), (masked, _)| {
        for (index, def) in spec.tables().iter().enumerate() {
            let (before, after) = (named(plain, &def.name), named(masked, &def.name));
            for (column, _) in before.columns() {
                if flag(spec, before, column) != Some(Phi::Date) {
                    continue;
                }
                for row in 0..before.len() {
                    let Some(Cell::Date32(was)) = cell_at(before, column, row) else {
                        continue;
                    };
                    let Some(Cell::Date32(now)) = cell_at(after, column, row) else {
                        panic!(
                            "{name} {}.{column} row {row}: a date became {:?}",
                            def.name,
                            cell_at(after, column, row)
                        );
                    };
                    let expected = match seed(spec, plain, index, row) {
                        Some(seed) => {
                            seeded += 1;
                            assert_ne!(
                                now, was,
                                "{name} {}.{column} row {row}: a shifted date kept its value",
                                def.name
                            );
                            was + mask.shift_days(seed)
                        }
                        None => year_start(was).unwrap(),
                    };
                    assert_eq!(
                        now, expected,
                        "{name} {}.{column} row {row}: the date moved by the wrong amount",
                        def.name
                    );
                }
            }
        }
    });
    assert!(seeded > 0, "some row has a seed to shift its dates by");
}

/// The diagnostics of `bytes` under its built-in spec, without and with `mask`.
fn found_plain_and_masked(bytes: &[u8], mask: &Mask) -> (Vec<Diagnostic>, Vec<Diagnostic>) {
    let (five, four) = common::builtins();
    let delims = oxedi_core::delimiters::Delimiters::from_isa(bytes).unwrap();
    let (_, _, plain) = common::run_builtin(&five, &four, bytes, delims, None);
    let (_, _, masked) = common::run_builtin(&five, &four, bytes, delims, Some(mask));
    (plain, masked)
}

/// The fixtures built to carry findings on flagged places: one finding each on
/// a claim id, a member id, a group number, a statement date and a line item
/// control number, under both versions.
#[test]
fn a_finding_on_a_flagged_place_has_its_datum_replaced() {
    for dates in [DateMode::Year, DateMode::Shift] {
        let mask = Mask::new(KEY, dates).unwrap();
        for (name, date) in [
            ("masked_findings_5010_sample.txt", "20241341"),
            ("masked_findings_4010_sample.txt", "241341"),
        ] {
            let (plain, masked) = found_plain_and_masked(&common::load_fixture(name), &mask);
            let datums = |found: &[Diagnostic]| -> Vec<String> {
                found
                    .iter()
                    .map(|d| String::from_utf8_lossy(&d.datum).into_owned())
                    .collect()
            };
            let plain = datums(&plain);
            let masked = datums(&masked);
            assert_eq!(plain.len(), 5, "{name}: {plain:?}");
            assert_eq!(masked.len(), plain.len(), "{name}");
            assert!(plain.iter().any(|d| d == date), "{name}");
            for (was, now) in plain.iter().zip(&masked) {
                assert_ne!(was, now, "{name} {dates:?}");
                assert!(is_token(now), "{name} {dates:?}: {now:?}");
            }
        }
    }
}

/// Edits of the balanced 5010 fixture that put a synthetic value where a
/// clear column reads only another occurrence of the segment: a patient name
/// without NM102, an insured's member id in NM108, a claim contact's PER03.
#[test]
fn a_datum_in_an_occurrence_no_clear_column_reads_is_masked() {
    let mask = Mask::new(KEY, DateMode::Year).unwrap();
    let fixture = String::from_utf8(common::load_fixture("balanced_5010_sample.txt")).unwrap();
    let patient = "NM1*QC*1*DOE*JANE****MI*MBR0001~";
    for (from, to, value) in [
        (
            patient,
            "NM1*QC*SYNTHSURNAME*JANE****MI*MBR0001~",
            "SYNTHSURNAME",
        ),
        (
            patient,
            &format!("{patient}NM1*IL*1*DOE*JOHN****MEMBERX9876*MI~"),
            "MEMBERX9876",
        ),
        (
            "DTM*233*20240105~",
            "DTM*233*20240105~PER*CX**5550001111~",
            "5550001111",
        ),
    ] {
        let (plain, masked) =
            found_plain_and_masked(fixture.replacen(from, to, 1).as_bytes(), &mask);
        let quotes = |found: &[Diagnostic]| found.iter().any(|d| d.to_string().contains(value));
        assert!(quotes(&plain), "{to}: a diagnostic quotes the value");
        assert!(!quotes(&masked), "{to}: masked, no diagnostic quotes it");
    }
}

/// The columns the 835 views mask beyond the claim's patient, dates and ids.
const NEWLY_MASKED: [(&str, &str); 11] = [
    ("payments", "trace_number"),
    ("payments", "payee_id"),
    ("payments", "payee_address"),
    ("payments", "payee_city"),
    ("payments", "payer_technical_contact_name"),
    ("payments", "payer_technical_contact_number"),
    ("payments", "payment_date"),
    ("payments", "production_date"),
    ("claims", "rendering_provider_id"),
    ("provider_adjustments", "fiscal_period_date"),
    ("provider_adjustments", "provider_id"),
];

/// A fixture that fills each of the eleven: under a mask each cell is a token
/// or a date reduced to its year, while a clear column reads as without one.
#[test]
fn a_mask_hides_the_eleven_newly_masked_columns() {
    let (five, four) = common::builtins();
    let mask = Mask::new(KEY, DateMode::Year).unwrap();
    let bytes = common::load_fixture("balanced_5010_sample.txt");
    let delims = oxedi_core::delimiters::Delimiters::from_isa(&bytes).unwrap();
    let (_, plain, _) = common::run_builtin(&five, &four, &bytes, delims, None);
    let (_, masked, _) = common::run_builtin(&five, &four, &bytes, delims, Some(&mask));
    for (table, column) in NEWLY_MASKED {
        let was = cell_at(named(&plain, table), column, 0).unwrap();
        let now = cell_at(named(&masked, table), column, 0).unwrap();
        let at = format!("{table}.{column}: {was:?} -> {now:?}");
        assert_ne!(was, now, "{at}");
        match (was, now) {
            (Cell::Binary(_), Cell::Binary(token)) => {
                assert!(is_token(&String::from_utf8_lossy(token)), "{at}")
            }
            (Cell::Date32(days), Cell::Date32(year)) => {
                assert_eq!(Some(year), year_start(days), "{at}")
            }
            _ => panic!("{at}"),
        }
    }
    for (table, column) in [
        ("payments", "payer_name"),
        ("payments", "total_payment_amount"),
    ] {
        let was = rendered(&plain, table, column, 0);
        assert!(was.is_some(), "{table}.{column}");
        assert_eq!(was, rendered(&masked, table, column, 0), "{table}.{column}");
    }
}

/// The masked columns of the classification and those that held a non-empty
/// cell in some file, each as `spec table.column`.
#[derive(Default)]
struct Agreement {
    masked: BTreeSet<String>,
    filled: BTreeSet<String>,
}

impl Agreement {
    /// Checks every cell of `plain` and `masked`, read with `spec` and the
    /// tables of `set` under a mask that reduces dates to the year, against
    /// the classification: a clear column is as read, a masked one differs
    /// wherever it is not empty, as its kind says; a column by row is not
    /// checked here.
    fn check(&mut self, name: &str, spec: &Spec, set: TableSet, plain: &Tables, masked: &Tables) {
        let rows = classification(spec, set).unwrap();
        let mask = Mask::new(KEY, DateMode::Year).unwrap();
        for (before, after) in plain.iter().zip(masked) {
            for (column, was) in before.columns() {
                let found = rows
                    .iter()
                    .find(|r| r.table == before.name() && r.column == *column);
                let at = format!("{name} {}.{column}", before.name());
                let state = found
                    .unwrap_or_else(|| panic!("{at}: not classified"))
                    .state;
                let key = format!("{} {}.{column}", spec.name(), before.name());
                if let ColumnState::Masked(_) = state {
                    self.masked.insert(key.clone());
                }
                let now = after.column(column).unwrap();
                for row in 0..before.len() {
                    let (was, now) = (was.get(row).unwrap(), now.get(row).unwrap());
                    let (at, filled) = (
                        format!("{at} row {row}"),
                        !matches!(was, Cell::Null | Cell::Binary(b"")),
                    );
                    match state {
                        ColumnState::Clear => assert_eq!(was, now, "{at}"),
                        ColumnState::ByRow => {}
                        ColumnState::Masked(_) if !filled => assert_eq!(was, now, "{at}"),
                        ColumnState::Masked(kind) => {
                            self.filled.insert(key.clone());
                            hidden(&mask, kind, was, now, &at);
                        }
                    }
                }
            }
        }
    }
}

/// Asserts `now` is how a mask hides `was`, a non-empty cell, as `kind`.
fn hidden(mask: &Mask, kind: MaskedAs, was: Cell<'_>, now: Cell<'_>, at: &str) {
    match (kind, was) {
        (MaskedAs::Name, Cell::Binary(text)) => {
            assert_eq!(now, Cell::Binary(&mask.text(Phi::Name, text)), "{at}")
        }
        (MaskedAs::Id, Cell::Binary(text)) => {
            assert_eq!(now, Cell::Binary(&mask.text(Phi::Id, text)), "{at}")
        }
        (MaskedAs::Date, Cell::Date32(days)) => {
            let year = year_start(days).map_or(Cell::Null, Cell::Date32);
            assert_eq!(now, year, "{at}");
            assert!(now != was || year_start(days) == Some(days), "{at}");
            return;
        }
        (MaskedAs::Empty, _) => assert_eq!(now, Cell::Null, "{at}"),
        _ => panic!("{at}: {kind:?} over {was:?}"),
    }
    assert_ne!(now, was, "{at}");
}

#[test]
fn the_table_agrees_with_a_masked_reading() {
    let mut agreement = Agreement::default();
    runs(DateMode::Year, |name, spec, (plain, _), (masked, _)| {
        agreement.check(name, spec, TableSet::Declared, plain, masked)
    });
    runs_837p(DateMode::Year, |name, spec, (plain, _), (masked, _)| {
        agreement.check(name, spec, TableSet::All, plain, masked)
    });
    // Every masked column of the 835 holds a value in some file; the 837P
    // fixtures leave most of its automatic columns empty.
    let unfilled = agreement.masked.difference(&agreement.filled);
    assert!(unfilled.into_iter().all(|key| key.starts_with("837 ")));
    assert!(agreement.filled.iter().any(|key| key.starts_with("837 ")));
}

#[test]
fn a_mask_without_lists_is_the_mask_of_before() {
    let (five, four) = common::builtins();
    let mask = Mask::new(KEY, DateMode::Shift).unwrap();
    for (name, bytes, delims) in common::all_files() {
        let spec = common::select(&five, &four, &bytes, delims);
        let listed = mask.clone().with_columns(spec, &[], &[]).unwrap();
        let document = Document::with_delimiters(&bytes[..], delims).unwrap();
        let before = Processor::run(spec, &document, Some(&mask));
        assert_eq!(
            Processor::run(spec, &document, Some(&listed)),
            before,
            "{name}"
        );
    }
}

/// `bytes` read with `spec` and the tables of `set`, under `mask`.
fn read_set<'a, 's>(
    bytes: &'a [u8],
    spec: &'s Spec,
    set: TableSet,
    mask: Option<&Mask>,
) -> Reading<'a, &'s Spec> {
    let spec = SpecChoice::Given(spec);
    let options = ReadOptions {
        spec,
        delimiters: DelimiterChoice::FromHeader,
        mask,
    };
    read_with(bytes, options, set).unwrap()
}

/// `bytes` read with the built-in 835 and the tables of `set`: without a
/// mask, under a mask with `dates`, and under that mask listing `show` and
/// `hide`.
fn readings<'a>(
    spec: &'a Spec,
    bytes: &'a [u8],
    (set, dates): (TableSet, DateMode),
    show: &[&str],
    hide: &[&str],
) -> [Reading<'a, &'a Spec>; 3] {
    let mask = Mask::new(KEY, dates).unwrap();
    let listed = mask.clone().with_columns(spec, show, hide).unwrap();
    [None, Some(&mask), Some(&listed)].map(|mask| read_set(bytes, spec, set, mask))
}

/// The cells of `table.column` in `tables`, as debug text.
fn cells(tables: &Tables, table: &str, column: &str) -> Vec<String> {
    let data = named(tables, table).column(column).unwrap();
    (0..data.len())
        .map(|row| format!("{:?}", data.get(row).unwrap()))
        .collect()
}

const BALANCED: &str = "balanced_5010_sample.txt";
const YEAR: (TableSet, DateMode) = (TableSet::Declared, DateMode::Year);

/// Showing the patient's id shows its cells and nothing else: every other
/// cell, those of the other columns that hold the same id included, and every
/// diagnostic are as the mask without lists gives them.
#[test]
fn a_shown_column_reads_as_without_a_mask() {
    let (spec, bytes) = (Spec::builtin_835(), common::load_fixture(BALANCED));
    let all = (TableSet::All, DateMode::Year);
    let [plain, masked, shown] = readings(&spec, &bytes, all, &["claims.patient_id"], &[]);
    let id = |reading: &Reading<'_, &Spec>| cells(&reading.tables, "claims", "patient_id");
    assert_eq!(id(&shown), id(&plain));
    assert_ne!(id(&masked), id(&plain));
    let mut holding_the_id = BTreeSet::new();
    for ((before, hidden), now) in plain.tables.iter().zip(&masked.tables).zip(&shown.tables) {
        for (column, data) in before.columns() {
            let at = format!("{}.{column}", before.name());
            if (0..data.len()).any(|row| data.get(row) == Some(Cell::Binary(b"MBR0001"))) {
                holding_the_id.insert(at.clone());
            }
            if at != "claims.patient_id" {
                assert_eq!(hidden.column(column), now.column(column), "{at}");
            }
        }
    }
    assert!(holding_the_id.contains("parties.id"), "{holding_the_id:?}");
    assert!(holding_the_id.len() > 2, "{holding_the_id:?}");
    assert_eq!(shown.diagnostics, masked.diagnostics);
}

#[test]
fn a_hidden_clear_column_is_masked_by_its_type() {
    let (spec, bytes) = (Spec::builtin_835(), common::load_fixture(BALANCED));
    let hide = ["claims.charge_amount", "payments.payer_name"];
    let [plain, masked, hidden] = readings(&spec, &bytes, YEAR, &[], &hide);
    let amounts = cells(&plain.tables, "claims", "charge_amount");
    assert!(amounts.iter().all(|cell| cell != "Null"), "{amounts:?}");
    let amounts = cells(&hidden.tables, "claims", "charge_amount");
    assert!(amounts.iter().all(|cell| cell == "Null"), "{amounts:?}");
    let names = named(&plain.tables, "payments")
        .column("payer_name")
        .unwrap();
    let Some(Cell::Binary(name)) = names.get(0) else {
        panic!("{names:?}")
    };
    let token = format!(
        "{:?}",
        Cell::Binary(&Mask::new(KEY, DateMode::Year).unwrap().text(Phi::Id, name))
    );
    assert_eq!(cells(&hidden.tables, "payments", "payer_name")[0], token);
    for (table, column) in [
        ("claims", "payment_amount"),
        ("claims", "patient_last_name"),
    ] {
        let [masked, hidden] =
            [&masked, &hidden].map(|reading| cells(&reading.tables, table, column));
        assert_eq!(hidden, masked, "{table}.{column}");
    }
}

#[test]
fn a_hidden_column_masks_its_datums_and_a_shown_one_unmasks_none() {
    let spec = Spec::builtin_835();
    let fixture = String::from_utf8(common::load_fixture(BALANCED)).unwrap();
    let bytes = fixture.replacen("CLP*CLM1001*1*300*", "CLP*CLM1001*1*30X0*", 1);
    let [_, masked, hidden] = readings(
        &spec,
        bytes.as_bytes(),
        YEAR,
        &[],
        &["claims.charge_amount"],
    );
    let quoting = |reading: &Reading<'_, &Spec>| {
        let quotes = |d: &&Diagnostic| d.datum == b"30X0" || d.to_string().contains("30X0");
        reading.diagnostics.iter().filter(quotes).count()
    };
    assert_eq!(quoting(&masked), 1, "a clear amount is quoted as written");
    assert_eq!(quoting(&hidden), 0);
    let token = Mask::new(KEY, DateMode::Year)
        .unwrap()
        .text(Phi::Id, b"30X0");
    assert!(hidden.diagnostics.iter().any(|d| d.datum == token));

    let rows = classification(&spec, TableSet::Declared).unwrap();
    let mut every_masked: Vec<String> = (rows.iter())
        .filter(|row| matches!(row.state, ColumnState::Masked(_)))
        .map(|row| format!("{}.{}", row.table, row.column))
        .collect();
    every_masked.sort();
    let names: Vec<&str> = every_masked.iter().map(String::as_str).collect();
    let bytes = common::load_fixture("masked_findings_5010_sample.txt");
    let [_, masked, shown] = readings(&spec, &bytes, YEAR, &names, &[]);
    assert_eq!(masked.diagnostics.len(), 5);
    assert_eq!(shown.diagnostics, masked.diagnostics);
    assert_eq!(shown.shown, every_masked);
}

#[test]
fn a_listed_name_the_reading_spec_lacks_changes_nothing() {
    let (name, bytes, delims) = common::fixtures_837p().swap_remove(0);
    let other = common::builtin_837p(name, &bytes, delims);
    let spec = Spec::builtin_835();
    let ours = spec.tables_of(TableSet::All).unwrap();
    let has = |def: &TableDef, column: &str| {
        let ours = ours.iter().find(|ours| ours.name == def.name);
        ours.is_some_and(|def| def.column(column).is_some())
    };
    let theirs = other.tables_of(TableSet::All).unwrap().iter();
    let columns = theirs.flat_map(|def| def.columns.iter().map(move |(column, _)| (def, column)));
    let listable = |def: &TableDef| matches!(def.kind, TableKind::Declared | TableKind::Automatic);
    let mut lacking = (columns.filter(|(def, column)| listable(def) && !has(def, column)))
        .map(|(def, column)| format!("{}.{column}", def.name));
    let [show, hide] = [(); 2].map(|()| lacking.next().unwrap());
    let mask = Mask::new(KEY, DateMode::Year).unwrap();
    let listed = mask
        .clone()
        .with_columns(other, &[&show], &[&hide])
        .unwrap();
    let bytes = common::load_fixture(BALANCED);
    let [masked, read] =
        [&mask, &listed].map(|mask| read_set(&bytes, &spec, TableSet::All, Some(mask)));
    assert_eq!(
        (&read.tables, &read.diagnostics),
        (&masked.tables, &masked.diagnostics)
    );
    assert!(read.shown.is_empty());
}

#[test]
fn shift_dates_still_work_with_the_seed_column_shown() {
    let (spec, bytes) = (Spec::builtin_835(), common::load_fixture(BALANCED));
    let claims = spec.table("claims").unwrap();
    assert_eq!(
        claims.phi_seed().map(|at| claims.columns[at].0.as_str()),
        Some("patient_id")
    );
    let shift = (TableSet::Declared, DateMode::Shift);
    let [plain, masked, shown] = readings(&spec, &bytes, shift, &["claims.patient_id"], &[]);
    for (table, column) in [
        ("claims", "statement_from"),
        ("services", "service_date"),
        ("claims", "patient_id"),
    ] {
        let [plain, masked, shown] =
            [&plain, &masked, &shown].map(|reading| cells(&reading.tables, table, column));
        assert_ne!(masked, plain, "{table}.{column}");
        assert_eq!(
            shown,
            if column == "patient_id" {
                plain
            } else {
                masked
            },
            "{table}.{column}"
        );
    }
}

#[test]
fn shown_lists_only_columns_the_spec_masks() {
    let (spec, bytes) = (Spec::builtin_835(), common::load_fixture(BALANCED));
    let show = [
        "claims.patient_id",
        "payments.payer_name",
        "claims.claim_id",
    ];
    let [plain, masked, listed] = readings(&spec, &bytes, YEAR, &show, &["claims.charge_amount"]);
    assert_eq!(listed.shown, ["claims.claim_id", "claims.patient_id"]);
    assert!(masked.shown.is_empty() && plain.shown.is_empty());
}

#[test]
fn a_batched_reading_reports_the_same_shown_columns() {
    let (spec, bytes) = (Spec::builtin_835(), common::load_fixture(BALANCED));
    let show = ["claims.patient_id", "services.service_date"];
    let mask = Mask::new(KEY, DateMode::Year)
        .unwrap()
        .with_columns(&spec, &show, &[])
        .unwrap();
    let whole = read_set(&bytes, &spec, TableSet::Declared, Some(&mask));
    let given = &spec;
    let spec = SpecChoice::Given(&given);
    let options = ReadOptions {
        spec,
        delimiters: DelimiterChoice::FromHeader,
        mask: Some(&mask),
    };
    let batches = Batches::new(&bytes, options, &BatchBy::default(), TableSet::Declared).unwrap();
    assert_eq!(batches.shown(), show);
    assert_eq!(whole.shown, show);
    let ids = batches.flat_map(|batch| cells(&batch.tables, "claims", "patient_id"));
    assert_eq!(
        ids.collect::<Vec<_>>(),
        cells(&whole.tables, "claims", "patient_id")
    );
}

/// Lists checked against the built-in apply only where the reading's column
/// of that name reads what it read there: with a spec whose
/// `claims.patient_id` reads the patient's last name and whose
/// `claims.charge_amount` reads another element, the show and the hide
/// change nothing and nothing is reported shown.
#[test]
fn a_list_applies_only_where_the_column_reads_what_it_read() {
    let builtin = Spec::builtin_835();
    let patched = Builtin::fallback().loaded().unwrap();
    let patch = r#"{"tables":{"claims":{"columns":{"patient_id":{"element":3},"charge_amount":{"element":4}}}}}"#;
    let patched = patched.merge_patch(patch).unwrap();
    let bytes = common::load_fixture(BALANCED);
    let mask = Mask::new(KEY, DateMode::Year).unwrap();
    let listed = (mask.clone())
        .with_columns(&builtin, &["claims.patient_id"], &["claims.charge_amount"])
        .unwrap();
    let [plain, masked, read] = [None, Some(&mask), Some(&listed)]
        .map(|mask| read_set(&bytes, &patched.spec, TableSet::All, mask));
    assert_eq!(
        cells(&plain.tables, "claims", "patient_id")[0],
        format!("{:?}", Cell::Binary(b"DOE"))
    );
    assert_eq!(
        (&read.tables, &read.diagnostics),
        (&masked.tables, &masked.diagnostics)
    );
    assert!(read.shown.is_empty());
}

#[test]
fn lists_checked_against_the_5010_apply_to_a_4010_reading() {
    let (five, four) = (Spec::builtin_835(), Spec::builtin_835_4010());
    let bytes = common::load_fixture("balanced_4010_sample.txt");
    let mask = Mask::new(KEY, DateMode::Year).unwrap();
    let listed = (mask.clone())
        .with_columns(&five, &["claims.patient_id"], &["claims.charge_amount"])
        .unwrap();
    let [plain, read] =
        [None, Some(&listed)].map(|mask| read_set(&bytes, &four, TableSet::Declared, mask));
    assert_eq!(read.shown, ["claims.patient_id"]);
    let ids = cells(&read.tables, "claims", "patient_id");
    assert_eq!(ids, cells(&plain.tables, "claims", "patient_id"));
    let amounts = cells(&read.tables, "claims", "charge_amount");
    assert!(amounts.iter().all(|cell| cell == "Null"), "{amounts:?}");
}

/// Hiding the payer's name hides every column that reads its place, an
/// automatic one included; `parties` follows the block's codes.
#[test]
fn a_hide_reaches_every_column_that_reads_its_place() {
    let (spec, bytes) = (Spec::builtin_835(), common::load_fixture(BALANCED));
    let all = (TableSet::All, DateMode::Year);
    let [plain, masked, hidden] = readings(&spec, &bytes, all, &[], &["payments.payer_name"]);
    let name = format!("{:?}", Cell::Binary(b"ACME HEALTH PLAN"));
    let mut readers = 0;
    for ((before, now), base) in plain.tables.iter().zip(&hidden.tables).zip(&masked.tables) {
        for (column, _) in before.columns() {
            let at = format!("{}.{column}", before.name());
            if matches!(before.name(), "parties" | "party_ids") {
                assert_eq!(now.column(column), base.column(column), "{at}");
            } else if cells(&plain.tables, before.name(), column).contains(&name) {
                readers += 1;
                assert!(
                    !cells(&hidden.tables, before.name(), column).contains(&name),
                    "{at}"
                );
            }
        }
    }
    assert!(readers > 1, "the name is read by more than one column");
}

/// The control numbers a mismatch quotes are masked where a list hides
/// their place.
#[test]
fn a_hidden_control_number_is_masked_in_its_mismatch() {
    let spec = Spec::builtin_835();
    let fixture = String::from_utf8(common::load_fixture(BALANCED)).unwrap();
    let st = fixture
        .lines()
        .find(|line| line.starts_with("ST*"))
        .unwrap()
        .to_owned();
    let control = st
        .trim_end_matches('~')
        .split('*')
        .nth(2)
        .unwrap()
        .to_owned();
    let se = fixture
        .lines()
        .find(|line| line.starts_with("SE*"))
        .unwrap();
    let (head, _) = se.rsplit_once('*').unwrap();
    let bytes = fixture.replacen(se, &format!("{head}*9999~"), 1);
    // No column reads SE02, so a list can hide only the opener's value.
    let reads_st02 = |source: &ColumnSource| {
        let st02 = |segment: &[u8], element| segment == b"ST" && element == 2;
        matches!(source, ColumnSource::Element { segment, element, component: None, .. }
            if st02(segment, *element))
    };
    let automatic = spec.automatic_tables().unwrap().iter();
    let hide: Vec<String> = (automatic.flat_map(|def| {
        let reading = def.columns.iter().filter(|(_, source)| reads_st02(source));
        reading
            .map(|(name, _)| format!("{}.{name}", def.name))
            .collect::<Vec<_>>()
    }))
    .collect();
    assert!(!hide.is_empty());
    let hide: Vec<&str> = hide.iter().map(String::as_str).collect();
    let [_, masked, hidden] = readings(&spec, bytes.as_bytes(), YEAR, &[], &hide);
    let mismatch = |reading: &Reading<'_, &Spec>| {
        let found = reading
            .diagnostics
            .iter()
            .find(|d| d.to_string().contains("does not match"));
        found.unwrap().to_string()
    };
    assert!(mismatch(&masked).contains(&control) && mismatch(&masked).contains("9999"));
    let text = mismatch(&hidden);
    assert!(!text.contains(&control) && text.contains("9999"), "{text}");
}

/// A column that holds structure is accepted in a list and changes nothing.
#[test]
fn a_listed_structure_column_changes_nothing() {
    let (spec, bytes) = (Spec::builtin_835(), common::load_fixture(BALANCED));
    let show = ["claims.row", "claims.payment"];
    let [_, masked, listed] = readings(
        &spec,
        &bytes,
        YEAR,
        &show,
        &["claims.segment", "services.claim"],
    );
    assert_eq!(
        (&listed.tables, &listed.diagnostics),
        (&masked.tables, &masked.diagnostics)
    );
    assert!(listed.shown.is_empty());
}
