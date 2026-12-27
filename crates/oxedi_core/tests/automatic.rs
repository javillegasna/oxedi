//! The automatic tables of whole files read with every table: each loop
//! that repeats has a row per instance, refers to the tables above it only
//! when it sits under one, and reads what the declared tables read.

mod common;

use std::collections::BTreeSet;
use std::sync::Arc;

use oxedi_core::api::{
    BatchBy, Batches, DelimiterChoice, ReadOptions, Reading, Spec, TableSet, Tables, read_with,
};
use oxedi_core::spec::{
    PARTIES_TABLE, PARTY_ID_COLUMNS, PARTY_IDS_TABLE, PartyColumn, TableDef, TableKind,
};

/// `bytes` read with the spec they declare and every table.
fn every_table(bytes: &[u8]) -> Reading<'_> {
    let options = ReadOptions::<Arc<Spec>>::default();
    read_with(bytes, options, TableSet::All).unwrap()
}

/// The cells of `column` of `table`, rendered (`∅` for null).
fn column(tables: &Tables, table: &str, column: &str) -> Vec<String> {
    let data = (tables.get(table)).and_then(|table| table.column(column));
    let data = data.unwrap_or_else(|| panic!("{table}.{column}"));
    (0..data.len())
        .map(|row| data.render(row).unwrap())
        .collect()
}

fn texts(values: &[&str]) -> Vec<String> {
    values.iter().map(ToString::to_string).collect()
}

#[test]
fn claims_of_two_subscribers_refer_to_the_patient_only_when_they_sit_under_one() {
    let bytes = common::load_fixture_837p("two_subscribers.837");
    let tables = every_table(&bytes).tables;
    let expect = |table: &str, name: &str, values: &[&str]| {
        assert_eq!(
            column(&tables, table, name),
            texts(values),
            "{table}.{name}"
        );
    };
    expect("2300", "row", &["1", "2", "3"]);
    expect("2300", "2000B", &["1", "1", "2"]);
    expect("2300", "2000C", &["∅", "1", "∅"]);
    let claims = ["CLAIM0903A", "CLAIM0903B", "CLAIM0903C"];
    expect("2300", "claim_information_clm01", &claims);
    expect("2400", "2300", &["1", "2", "3"]);
    expect("2400", "2000C", &["∅", "1", "∅"]);
    let codes = ["99213", "99212", "99214"];
    expect("2400", "professional_service_sv101_02", &codes);
    expect("2400", "date_service_date_dtp03", &["20240215"; 3]);
    let names = ["TESTPERSON", "SAMPLEPERSON"];
    expect("2000B", "subscriber_name_nm103", &names);
    expect("2000C", "2000B", &["1"]);
    expect("2000C", "patient_name_nm104", &["ETA"]);
}

#[test]
fn every_automatic_loop_table_has_a_row_per_instance() {
    for (name, bytes, _) in common::fixtures_837p_all() {
        let reading = every_table(&bytes);
        let automatic = reading.spec.spec().automatic_tables().unwrap();
        let named = |table: &str| automatic.iter().any(|def| def.name == table);
        let edges = common::edges(&reading.tables);
        let isa = reading
            .document
            .segments()
            .filter(|s| s.id == b"ISA")
            .count();
        let loop_table =
            |def: &&TableDef| def.kind == TableKind::Automatic && def.segment.is_none();
        for def in automatic.iter().filter(loop_table) {
            let table = reading.tables.get(&def.name).unwrap();
            let rows = column(&reading.tables, &def.name, "row");
            let children: Vec<_> = edges.iter().filter(|edge| edge.0 == def.name).collect();
            let count = if def.name == "interchange" {
                isa
            } else {
                children.len()
            };
            assert_eq!(table.len(), count, "{name} {}", def.name);
            for (at, row) in rows.iter().enumerate() {
                let Some(edge) = children.iter().find(|edge| edge.1.to_string() == *row) else {
                    continue;
                };
                if named(&edge.2) {
                    let above = column(&reading.tables, &def.name, &edge.2);
                    assert_eq!(
                        above[at],
                        edge.3.to_string(),
                        "{name} {} row {row}",
                        def.name
                    );
                }
            }
        }
    }
}

#[test]
fn every_table_of_the_837p_has_a_row_in_a_clean_fixture() {
    let (mut every, mut filled) = (BTreeSet::new(), BTreeSet::new());
    for (_, bytes, _) in common::fixtures_837p() {
        for table in &every_table(&bytes).tables {
            every.insert(table.name().to_string());
            if !table.is_empty() {
                filled.insert(table.name().to_string());
            }
        }
    }
    let uncovered: Vec<_> = every.difference(&filled).collect();
    assert!(!every.is_empty());
    assert!(uncovered.is_empty(), "no fixture fills {uncovered:?}");
}

/// Whether two rows of `def` refer to the same rows of every table above.
fn repeats_under_a_parent(tables: &Tables, every: &[TableDef], def: &TableDef) -> bool {
    let above: Vec<_> = (def.ancestors.iter())
        .map(|&at| column(tables, &def.name, &every[at].reference))
        .collect();
    let rows = tables.get(&def.name).map_or(0, |table| table.len());
    let parents: BTreeSet<Vec<&String>> = (0..rows)
        .map(|row| above.iter().map(|cells| &cells[row]).collect())
        .collect();
    parents.len() < rows
}

#[test]
fn every_automatic_table_of_the_837p_repeats_under_one_parent_in_a_clean_fixture() {
    // The writer takes one interchange per file.
    let mut repeated = BTreeSet::from(["interchange".to_string()]);
    let mut names = BTreeSet::new();
    for (_, bytes, _) in common::fixtures_837p() {
        let reading = every_table(&bytes);
        let every = reading.spec.spec().tables_of(TableSet::All).unwrap();
        for def in every.iter().filter(|def| def.kind == TableKind::Automatic) {
            names.insert(def.name.clone());
            if repeats_under_a_parent(&reading.tables, every, def) {
                repeated.insert(def.name.clone());
            }
        }
    }
    let single: Vec<_> = names.difference(&repeated).collect();
    assert!(!names.is_empty());
    assert!(single.is_empty(), "no fixture repeats {single:?}");
}

#[test]
fn the_835_automatic_tables_read_what_the_declared_ones_read() {
    let bytes = common::load_fixture("balanced_5010_sample.txt");
    let tables = every_table(&bytes).tables;
    let same = |(table, name): (&str, &str), (declared, as_declared): (&str, &str)| {
        let (automatic, declared) = (
            column(&tables, table, name),
            column(&tables, declared, as_declared),
        );
        assert_eq!(automatic, declared, "{table}.{name}");
    };
    same(
        ("2100", "claim_payment_information_clp01"),
        ("claims", "claim_id"),
    );
    same(("2100", "row"), ("claims", "row"));
    same(("2100", "transaction"), ("claims", "payment"));
    let procedure = ("2110", "service_payment_information_svc01_02");
    same(procedure, ("services", "procedure_code"));
    same(("2110", "2100"), ("services", "claim"));
}

#[test]
fn batches_with_every_table_add_up_to_the_whole_reading() {
    let bytes = common::load_fixture_837p("two_subscribers.837");
    let whole = column(
        &every_table(&bytes).tables,
        "2300",
        "claim_information_clm01",
    );
    let options = ReadOptions::<&Arc<Spec>>::default();
    let by = BatchBy::Loop("2300".into());
    let batches = Batches::new(&bytes, options, &by, TableSet::All).unwrap();
    let joined: Vec<String> = batches
        .filter(|batch| {
            batch
                .tables
                .get("2300")
                .is_some_and(|table| !table.is_empty())
        })
        .flat_map(|batch| column(&batch.tables, "2300", "claim_information_clm01"))
        .collect();
    assert_eq!(joined, whole);
}

#[test]
fn repeating_segments_of_the_837p_are_rows() {
    let expect = |file: &str, table: &str, cells: &[(&str, &str)]| {
        let tables = every_table(&common::load_fixture_837p(file)).tables;
        for &(name, value) in cells {
            let values = column(&tables, table, name);
            assert_eq!(values, [value], "{file} {table}.{name}");
        }
    };
    let contact = "1000A_submitter_edi_contact_information";
    expect(
        "subscriber_claims.837",
        contact,
        &[
            ("per01", "IC"),
            ("per02", "EDI DESK"),
            ("per03", "TE"),
            ("per04", "5555550100"),
            ("transaction", "1"),
        ],
    );
    let certification = "2300_ambulance_certification";
    expect(
        "service_lines.837",
        certification,
        &[
            ("crc01", "07"),
            ("crc02", "Y"),
            ("crc03", "01"),
            ("2300", "2"),
        ],
    );
}

#[test]
fn every_cas_segment_is_a_row_of_an_adjustment_table() {
    for (name, bytes, delims) in common::all_files() {
        let options = ReadOptions::<Arc<Spec>> {
            delimiters: DelimiterChoice::Given(delims),
            ..ReadOptions::default()
        };
        let reading = read_with(&bytes[..], options, TableSet::All).unwrap();
        let cas = (reading.document.segments())
            .filter(|segment| segment.id == b"CAS")
            .count();
        let rows = |table: &str| reading.tables.get(table).map(|table| table.len());
        let rows = |table: &str| rows(table).unwrap_or_else(|| panic!("{name} {table}"));
        let adjustments = rows("2100_claim_adjustment") + rows("2110_service_adjustment");
        assert_eq!(adjustments, cas, "{name}");
    }
}

/// The rows of the `parties` table, each as its rendered cells by column.
fn parties(tables: &Tables) -> Vec<[String; 12]> {
    party_rows(tables, PARTIES_TABLE, PartyColumn::ALL)
}

/// The rows of `table`, whose columns are `columns`, each as its cells.
fn party_rows<const N: usize>(
    tables: &Tables,
    table: &str,
    columns: [PartyColumn; N],
) -> Vec<[String; N]> {
    let cells = columns.map(|at| column(tables, table, at.name()));
    let row = |at: usize| cells.each_ref().map(|cells| cells[at].clone());
    (0..cells.first().map_or(0, Vec::len)).map(row).collect()
}

#[test]
fn the_835_lists_a_claims_parties() {
    let bytes = common::load_fixture("balanced_5010_sample.txt");
    let rows = parties(&every_table(&bytes).tables);
    let loops = ["1000A", "1000B", "2100"];
    for [loop_, row, _, of_loop, of_row, ..] in &rows {
        assert!(loops.contains(&loop_.as_str()), "{loop_}");
        if loop_ == "2100" {
            assert_eq!((of_loop, of_row), (loop_, row));
        }
    }
    let payer = rows.iter().find(|row| row[0] == "1000A").unwrap();
    assert_eq!((payer[5].as_str(), payer[6].as_str()), ("PR", "payer"));
}

#[test]
fn the_837p_lists_a_billing_provider() {
    let bytes = common::load_fixture_837p("subscriber_claims.837");
    let rows = parties(&every_table(&bytes).tables);
    let provider = rows
        .iter()
        .find(|row| row[6] == "billing_provider")
        .unwrap();
    // The provider's name opens 2010AA, so it belongs to the 2000A above.
    let place = [&provider[0], &provider[3], &provider[4]];
    assert_eq!(place, ["2010AA", "2000A", "1"]);
}

#[test]
fn the_837p_lists_the_billing_providers_id() {
    let bytes = common::load_fixture_837p("subscriber_claims.837");
    let tables = every_table(&bytes).tables;
    let [functions, kinds] =
        ["function", "id_kind"].map(|name| column(&tables, PARTY_IDS_TABLE, name));
    let mut ids = functions.iter().zip(&kinds);
    let npi =
        |(function, kind): (&String, &String)| function == "billing_provider_name" && kind == "npi";
    assert!(ids.any(npi), "{functions:?} {kinds:?}");
}

#[test]
fn the_837p_lists_a_billing_providers_tax_id() {
    let bytes = common::load_fixture_837p("subscriber_claims.837");
    let tables = every_table(&bytes).tables;
    let ids = party_rows(&tables, PARTY_IDS_TABLE, PARTY_ID_COLUMNS);
    let at = |kind: &str| {
        let provider = |id: &[String; 6]| id[2] == "billing_provider_name" && id[4] == kind;
        ids.iter().position(provider).unwrap()
    };
    let (npi, tax_id) = (at("npi"), at("tax_id"));
    assert_eq!((tax_id, &ids[tax_id][..3]), (npi + 1, &ids[npi][..3]));
    assert_eq!(ids[tax_id][3..], ["EI", "tax_id", "990000001"]);
}

#[test]
fn the_835_claim_loop_lists_no_ids_segment() {
    // A rendering provider's license number in the claim loop, an id kind.
    let bytes = common::load_fixture("balanced_5010_sample.txt");
    let bytes = common::inserted(bytes, b"DTM*232", b"REF*0B*LIC0001~");
    let tables = every_table(&bytes).tables;
    let held = column(&tables, "2100_rendering_provider_identification", "ref02");
    assert_eq!(held, ["LIC0001"]);
    let (parties, ids) = (parties(&tables), PARTY_ID_COLUMNS);
    let ids = party_rows(&tables, PARTY_IDS_TABLE, ids);
    let claims: Vec<_> = ids.iter().filter(|id| id[0] == "2100").collect();
    assert!(!claims.is_empty());
    for id in claims {
        let own = |party: &[String; 12]| party[..3] == id[..3] && party[9] == id[3];
        assert!(parties.iter().any(own), "{id:?}");
    }
}

#[test]
fn a_stream_of_batches_gives_each_party_once() {
    let bytes = common::load_fixture_837p("two_subscribers.837");
    let options = ReadOptions::<&Arc<Spec>>::default();
    let by = BatchBy::Loop("2300".into());
    let batches = Batches::new(&bytes, options, &by, TableSet::All).unwrap();
    let joined: Vec<_> = batches.flat_map(|batch| parties(&batch.tables)).collect();
    assert_eq!(joined, parties(&every_table(&bytes).tables));
}
