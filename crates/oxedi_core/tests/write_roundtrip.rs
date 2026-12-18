//! Parse, write the tables back, parse again: the tables match on every
//! column the writer consumes, and the written file reads without a
//! diagnostic, for every sample and fixture that reads clean and balances;
//! a kept file is written with its own findings allowed and reads back with
//! them. The others are refused when written strictly, with exactly the findings
//! that `allow_findings` returns along with a file that still parses into the
//! spec's tables.

mod common;

use std::path::{Path, PathBuf};

use oxedi_core::column::{Cell, Table, Tables};
use oxedi_core::spec_load::derivation;
use oxedi_core::write::{Envelope, WriteError, write, write_with_findings};
use oxedi_core::{
    document::Document,
    process::Processor,
    spec::{Spec, TableSet},
};
use sha2::{Digest, Sha256};

/// The files that read without a diagnostic.
const CLEAN: &[&str] = &[
    "edi835_test_davisvision.RMT",
    "edi835_test_united.rmt",
    "edi835_test_versant.RMT",
    "emedny_sample.txt",
    "united_healthcare_legacy_sample.txt",
    "balanced_5010_sample.txt",
    "balanced_4010_sample.txt",
    "edge_cases_5010_sample.txt",
    "edge_cases_4010_sample.txt",
];

/// The real payer file whose rendering provider name lacks the NM108 and NM109
/// the guide requires: strict writing refuses it, so it is written with exactly
/// those findings allowed and then checked as a clean file is. Each file maps to
/// the element each of its diagnostics names, in order.
const KEPT: &[(&str, &[&str])] = &[("edi835_test_eyemed.RMT", &["NM108", "NM109"])];

/// The elements a clean or kept file's own diagnostics name, in order: none
/// for a clean file, `None` for a file that is neither.
fn own_diagnostics(name: &str) -> Option<&'static [&'static str]> {
    let kept = KEPT
        .iter()
        .find(|(file, _)| *file == name)
        .map(|(_, own)| *own);
    kept.or(CLEAN.contains(&name).then_some(&[][..]))
}

/// Whether `texts` name exactly `elements`, one each, in order.
fn name_in_order(texts: &[String], elements: &[&str]) -> bool {
    texts.len() == elements.len()
        && texts
            .iter()
            .zip(elements)
            .all(|(text, element)| text.contains(&format!("element {element} ")))
}

/// 2024-01-01 at 12:30.
fn envelope() -> Envelope {
    Envelope::new("ZZ", "SENDER", "ZZ", "RECEIVER", 19_723, 45_000)
}

/// Every difference between two projections, on every column but the
/// anchor segment's index (the written file holds fewer segments).
fn differences(before: &Tables, after: &Tables) -> Vec<String> {
    let mut found = Vec::new();
    for table in before {
        let Some(other) = after.get(table.name()) else {
            found.push(format!("{} is missing", table.name()));
            continue;
        };
        if table.len() != other.len() {
            found.push(format!(
                "{}: {} rows, then {}",
                table.name(),
                table.len(),
                other.len()
            ));
            continue;
        }
        for (name, column) in table.columns() {
            if name == "segment" {
                continue;
            }
            let Some(written) = other.column(name) else {
                found.push(format!("{}.{name} is missing", table.name()));
                continue;
            };
            for row in 0..table.len() {
                if column.get(row) != written.get(row) {
                    found.push(format!(
                        "{}.{name} row {row}: {:?}, then {:?}",
                        table.name(),
                        column.render(row),
                        written.render(row)
                    ));
                }
            }
        }
    }
    found
}

fn read(spec: &Spec, bytes: &[u8]) -> (Tables, Vec<String>) {
    let document = Document::parse(bytes).expect("the written file has an ISA");
    let (tables, diagnostics) = Processor::run(spec, &document, None);
    (
        tables,
        diagnostics.iter().map(ToString::to_string).collect(),
    )
}

#[test]
fn clean_files_write_back_to_the_same_tables() {
    let (five, four) = common::builtins();
    for (name, bytes, delims) in common::all_files() {
        let Some(own) = own_diagnostics(&name) else {
            continue;
        };
        let (spec, tables, diagnostics) = common::run_builtin(&five, &four, &bytes, delims, None);
        let texts: Vec<String> = diagnostics.iter().map(ToString::to_string).collect();
        assert!(
            name_in_order(&texts, own),
            "{name} reads with its own diagnostics: {texts:?}"
        );
        let written = match write_with_findings(spec, &tables, &envelope()) {
            Ok((written, findings)) => {
                let texts: Vec<String> = findings.iter().map(ToString::to_string).collect();
                assert!(name_in_order(&texts, own), "{name}: {texts:?}");
                written
            }
            Err(error) => panic!("{name}: {error}"),
        };
        if own.is_empty() {
            assert_eq!(
                write(spec, &tables, &envelope()).ok(),
                Some(written.clone()),
                "{name}"
            );
        }
        let (again, diagnostics) = read(spec, &written);
        assert!(name_in_order(&diagnostics, own), "{name}: {diagnostics:?}");
        assert_eq!(differences(&tables, &again), Vec::<String>::new(), "{name}");
        let rows: usize = tables.iter().map(|table| table.len()).sum();
        println!("{name}: {rows} rows, {} bytes written", written.len());
    }
}

#[test]
fn an_automatic_table_given_to_the_writer_is_refused() {
    let (five, four) = common::builtins();
    let bytes = common::load_fixture("balanced_5010_sample.txt");
    let delims = oxedi_core::delimiters::Delimiters::from_isa(&bytes).unwrap();
    let spec = common::select(&five, &four, &bytes, delims);
    let document = Document::with_delimiters(&bytes[..], delims).unwrap();
    let every = Processor::run_with(spec, &document, None, TableSet::All, derivation());
    let (tables, _) = every.unwrap();
    // The first automatic table in the reading's order.
    let table = "1000A_additional_payer_identification".to_string();
    assert_eq!(
        write(spec, &tables, &envelope()),
        Err(WriteError::AutomaticTable { table })
    );
}

/// Asserts that the 835's writer (the 837P's refuses it whole) refuses `table` as automatic.
fn assert_refused_as_automatic(table: &str) {
    let spec = Spec::builtin_835();
    let tables = Tables::new(vec![Table::new(table, Vec::new())]);
    let table = table.to_string();
    assert_eq!(
        write(&spec, &tables, &envelope()),
        Err(WriteError::AutomaticTable { table })
    );
}

#[test]
fn writing_the_parties_table_is_refused_as_an_automatic_table() {
    assert_refused_as_automatic("parties");
}

#[test]
fn writing_party_ids_is_refused_as_an_automatic_table() {
    assert_refused_as_automatic("party_ids");
}

#[test]
fn a_name_no_table_has_given_to_the_writer_stays_unknown() {
    let spec = Spec::builtin_835();
    let tables = Tables::new(vec![Table::new("nope", Vec::new())]);
    let Err(WriteError::UnknownTable(unknown)) = write(&spec, &tables, &envelope()) else {
        panic!("a name no table has is an unknown table");
    };
    assert_eq!(unknown.name, "nope");
}

#[test]
fn rows_without_their_row_column_take_their_position_from_1() {
    let (five, four) = common::builtins();
    let bytes = common::load_fixture("balanced_5010_sample.txt");
    let delims = oxedi_core::delimiters::Delimiters::from_isa(&bytes).expect("an ISA");
    let (spec, tables, _) = common::run_builtin(&five, &four, &bytes, delims, None);
    let services = tables.get("services").expect("the sample has services");
    assert!(services.len() > 1, "the sample has several services");
    let mut rebuilt = Table::with_columns(
        "services",
        services
            .columns()
            .iter()
            .filter(|(name, _)| name != "row")
            .map(|(name, data)| (name.clone(), data.clone())),
    );
    for row in 0..services.len() {
        let cells: Vec<Cell> = services
            .columns()
            .iter()
            .filter(|(name, _)| name != "row")
            .map(|(_, data)| data.get(row).expect("a cell per row"))
            .collect();
        rebuilt.push_row(&cells).expect("the copied row fits");
    }
    let without_row = Tables::new(
        tables
            .iter()
            .filter(|table| table.name() != "edges")
            .map(|table| {
                if table.name() == "services" {
                    rebuilt.clone()
                } else {
                    table.clone()
                }
            })
            .collect(),
    );
    let written = write(spec, &tables, &envelope()).expect("the tables as read are written");
    assert_eq!(
        write(spec, &without_row, &envelope()).expect("the tables without services.row"),
        written
    );
}

#[test]
fn files_with_findings_write_only_when_allowed() {
    let (five, four) = common::builtins();
    for (name, bytes, delims) in common::all_files() {
        if CLEAN.contains(&name.as_str()) {
            continue;
        }
        let (spec, tables, _) = common::run_builtin(&five, &four, &bytes, delims, None);
        let (written, findings) = write_with_findings(spec, &tables, &envelope()).unwrap();
        assert!(!findings.is_empty(), "{name}");
        match write(spec, &tables, &envelope()) {
            Err(WriteError::Findings(refused)) => assert_eq!(refused, findings, "{name}"),
            other => panic!("{name}: {other:?}"),
        }
        let (again, _) = read(spec, &written);
        assert_eq!(again.len(), tables.len(), "{name}");
    }
}

/// The directory of the golden that pins the written bytes.
fn write_golden_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/write")
}

/// The bytes `write_with_findings` gives for the tables each clean or kept
/// file reads into, under the fixed [`envelope`], are pinned by their sha256,
/// one `<file> <hex digest>` line per file in `common::all_files` order. The
/// pin is on the writer's output, not on the input file: the input never comes
/// back byte for byte, because the envelope is the caller's and the writer
/// spells every segment its own way. A change to how tables are read or
/// identified that leaves this golden as it is writes exactly what the code
/// before it wrote.
#[test]
fn written_files_keep_their_bytes() {
    let (five, four) = common::builtins();
    let mut text = String::new();
    for (name, bytes, delims) in common::all_files() {
        if own_diagnostics(&name).is_none() {
            continue;
        }
        let (spec, tables, _) = common::run_builtin(&five, &four, &bytes, delims, None);
        let written = match write_with_findings(spec, &tables, &envelope()) {
            Ok((written, _)) => written,
            Err(error) => panic!("{name}: {error}"),
        };
        let hex: String = Sha256::digest(&written)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        text.push_str(&format!("{name} {hex}\n"));
    }
    let dir = write_golden_dir();
    let path = dir.join("written.sha256.txt");
    let failures = common::compare_goldens(&dir, &[(path, text)], &[]);
    assert!(failures.is_empty(), "{failures:#?}");
}
