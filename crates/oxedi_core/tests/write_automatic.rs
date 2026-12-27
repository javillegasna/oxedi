//! The writer on the automatic tables of whole files: what a file reads into
//! writes a file that reads into the same tables, and the tables given say
//! which set is written, with a mix or a missing envelope reported.

mod common;

use common::{rebuild, set};
use oxedi_core::column::{Cell, Table, Tables};
use oxedi_core::delimiters::Delimiters;
use oxedi_core::document::Document;
use oxedi_core::process::Processor;
use oxedi_core::spec::{ColumnSource, EDGES_TABLE, PARTIES_TABLE, PARTY_IDS_TABLE};
use oxedi_core::spec::{Spec, TableDef, TableKind, TableSet};
use oxedi_core::spec_load::derivation;
use oxedi_core::write::{Envelope, Finding, WriteError, write, write_with_findings};

const FILE: &str = "balanced_5010_sample.txt";

fn envelope() -> Envelope {
    Envelope::new("ZZ", "SENDER", "ZZ", "RECEIVER", 19_723, 45_000)
}

/// Every table `bytes` reads into but the ones of a kind in `left_out`.
fn tables(spec: &Spec, bytes: &[u8], delims: Delimiters, left_out: &[TableKind]) -> Tables {
    let document = Document::with_delimiters(bytes, delims).expect("the file reads");
    let every = Processor::run_with(spec, &document, None, TableSet::All, derivation());
    let (tables, _) = every.expect("the built-ins derive their automatic tables");
    let defs = spec.tables_of(TableSet::All).expect("derived above");
    let kind = |table: &Table| {
        defs.iter()
            .find(|def| def.name == table.name())
            .unwrap()
            .kind
    };
    let kept = tables
        .iter()
        .filter(|table| !left_out.contains(&kind(table)));
    Tables::new(kept.cloned().collect())
}

/// The 835 spec and the tables but the declared ones [`FILE`] reads into.
fn read() -> (Spec, Tables) {
    let (spec, bytes) = (Spec::builtin_835(), common::load_fixture(FILE));
    let delims = Delimiters::from_isa(&bytes).expect("the sample has an ISA");
    let tables = tables(&spec, &bytes, delims, &[TableKind::Declared]);
    (spec, tables)
}

/// The tables without the ones named.
fn without(tables: &Tables, names: &[&str]) -> Tables {
    let kept = tables.iter().filter(|table| !names.contains(&table.name()));
    Tables::new(kept.cloned().collect())
}

/// The tables with every column of a loop table that refers to a table above
/// it empty.
fn without_references(spec: &Spec, tables: &Tables) -> Tables {
    let every = spec.tables_of(TableSet::All).unwrap();
    let loops = every
        .iter()
        .filter(|def| def.kind == TableKind::Automatic && def.segment.is_none());
    loops.fold(tables.clone(), |tables, def| {
        let refers = |name: &str| {
            def.ancestors
                .iter()
                .any(|&above| every[above].reference == name)
        };
        rebuild(&tables, &def.name, None, |column, _, cell| {
            if refers(column) { Cell::Null } else { cell }
        })
    })
}

/// Whether a column holds what the written file says its own way: the index
/// of a segment, and the header of an envelope loop.
fn is_the_writers(spec: &Spec, def: &TableDef, column: &str) -> bool {
    let of_the_envelope = |&id| {
        let anchor = spec.get(id);
        let header = &anchor.trigger.segment;
        anchor.control.is_some()
            && matches!(def.column(column), Some(ColumnSource::Element { segment, .. }) if segment == header)
    };
    column == "segment" || def.loops.iter().any(of_the_envelope)
}

/// Every cell of the automatic tables of `read` that `written` holds another
/// value in, but the columns [`is_the_writers`] names.
fn differences(spec: &Spec, read: &Tables, written: &Tables) -> Vec<String> {
    let mut found = Vec::new();
    for def in spec.automatic_tables().unwrap() {
        let (Some(table), Some(other)) = (read.get(&def.name), written.get(&def.name)) else {
            continue;
        };
        if table.len() != other.len() {
            found.push(format!(
                "{}: {} rows, then {}",
                def.name,
                table.len(),
                other.len()
            ));
        }
        let compared = table
            .columns()
            .iter()
            .filter(|(name, _)| !is_the_writers(spec, def, name));
        for (name, column) in compared {
            let written = other.column(name).expect("one spec gives one schema");
            // An empty element at the end of its segment is not written.
            let left_out = |row| {
                column.get(row) == Some(Cell::Binary(b"")) && written.get(row) == Some(Cell::Null)
            };
            let differs = |&row: &usize| column.get(row) != written.get(row) && !left_out(row);
            let shown = |row| format!("{}.{name} row {row}: {:?}", def.name, column.render(row));
            found.extend((0..table.len()).filter(differs).map(shown));
        }
    }
    found
}

#[test]
fn the_automatic_tables_of_every_835_write_back_to_the_same_tables() {
    let (five, four) = common::builtins();
    let left_out = [TableKind::Declared, TableKind::Parties, TableKind::PartyIds];
    for (name, bytes, delims) in common::all_files() {
        let spec = common::select(&five, &four, &bytes, delims);
        let read = tables(spec, &bytes, delims, &left_out);
        let mut envelope = envelope();
        // A composite the spec does not split keeps its file's separator.
        let repetition = delims.repetition.unwrap_or(b'^');
        envelope.delimiters = delims.with_repetition(repetition);
        let (written, _) = write_with_findings(spec, &read, &envelope)
            .unwrap_or_else(|error| panic!("{name}: {error}"));
        let own = Delimiters::from_isa(&written).expect("the written file has an ISA");
        let again = tables(spec, &written, own, &left_out);
        assert_eq!(
            differences(spec, &read, &again),
            Vec::<String>::new(),
            "{name}"
        );
    }
}

#[test]
fn declared_and_automatic_tables_together_are_refused_in_either_order() {
    let spec = Spec::builtin_835();
    let table = |name: &str| Table::new(name, Vec::new());
    for names in [["claims", "2100"], ["2100", "claims"]] {
        let given = Tables::new(names.map(table).into());
        assert_eq!(
            write_with_findings(&spec, &given, &envelope()),
            Err(WriteError::MixedTables {
                declared: "claims".into(),
                automatic: "2100".into(),
            })
        );
    }
}

#[test]
fn the_party_tables_are_ignored_with_either_set() {
    let (spec, automatic) = read();
    let parties = [PARTIES_TABLE, PARTY_IDS_TABLE];
    let written = write(&spec, &automatic, &envelope()).expect("the sample writes");
    let alone = without(&automatic, &parties);
    assert_eq!(write(&spec, &alone, &envelope()), Ok(written));

    let bytes = common::load_fixture(FILE);
    let delims = Delimiters::from_isa(&bytes).unwrap();
    let declared = tables(&spec, &bytes, delims, &[TableKind::Automatic]);
    let written = write(&spec, &declared, &envelope()).expect("the sample writes");
    let alone = without(&declared, &parties);
    assert_eq!(write(&spec, &alone, &envelope()), Ok(written));
}

#[test]
fn a_name_no_table_has_is_unknown_among_the_automatic_tables() {
    let (spec, tables) = read();
    let given = tables
        .iter()
        .cloned()
        .chain([Table::new("2105", Vec::new())]);
    let Err(WriteError::UnknownTable(unknown)) =
        write(&spec, &Tables::new(given.collect()), &envelope())
    else {
        panic!("a name no table has is an unknown table");
    };
    assert_eq!(unknown.name, "2105");
    assert!(unknown.tables.iter().any(|name| name == "2100"));
    assert!(!unknown.tables.iter().any(|name| name == "claims"));
}

#[test]
fn the_edges_alone_place_the_rows_of_the_loop_tables() {
    let (spec, tables) = read();
    let written = write(&spec, &tables, &envelope()).expect("the sample writes");
    let bare = without_references(&spec, &tables);
    assert_eq!(write(&spec, &bare, &envelope()), Ok(written));
}

#[test]
fn rows_with_neither_references_nor_edges_have_no_place() {
    let (spec, tables) = read();
    let bare = without(&without_references(&spec, &tables), &[EDGES_TABLE]);
    let (_, findings) = write_with_findings(&spec, &bare, &envelope()).unwrap();
    assert!(
        findings.contains(&Finding::MissingParent {
            table: "2100".into(),
            row: 0,
            column: "2000".into(),
            value: None,
            parent: "2000".into(),
        }),
        "{findings:?}"
    );
}

#[test]
fn an_envelope_table_left_out_is_a_finding_that_names_it() {
    let (spec, tables) = read();
    for table in ["interchange", "group", "transaction"] {
        let given = without(&tables, &[table, EDGES_TABLE]);
        let missing = Finding::NoEnvelopeRow {
            table: table.into(),
        };
        match write(&spec, &given, &envelope()) {
            Err(WriteError::Findings(findings)) => assert_eq!(findings.first(), Some(&missing)),
            other => panic!("{table}: {other:?}"),
        }
    }
}

#[test]
fn a_second_interchange_row_is_refused() {
    let (spec, tables) = read();
    let twice = rebuild(&tables, "interchange", Some(&[0, 0]), |_, _, cell| cell);
    assert_eq!(
        write_with_findings(&spec, &twice, &envelope()),
        Err(WriteError::SeveralInterchanges {
            table: "interchange".into(),
            rows: 2,
        })
    );
}

#[test]
fn the_header_columns_of_the_envelope_tables_are_ignored() {
    let (spec, tables) = read();
    let written = write(&spec, &tables, &envelope()).expect("the sample writes");
    let column = "functional_group_header_gs02";
    let edited = set(&tables, "group", column, 0, Cell::Binary(b"OTHER"));
    assert_eq!(write(&spec, &edited, &envelope()), Ok(written));
}

#[test]
fn a_segment_row_is_written_in_the_loop_flattened_into_its_row() {
    let (spec, tables) = read();
    let empty = rebuild(&tables, "transaction", None, |column, _, cell| {
        if column.starts_with("payer_") {
            Cell::Null
        } else {
            cell
        }
    });
    let (written, _) = write_with_findings(&spec, &empty, &envelope()).unwrap();
    let written = String::from_utf8_lossy(&written);
    assert!(written.contains("~PER*BL*EDI SUPPORT*TE*8005559876*EM*edi@example.com~"));
}
