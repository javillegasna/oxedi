//! The automatic tables a spec derives the first time every table is asked
//! for.

use crate::spec::test_support::{spec, two_parents, two_parents_with};
use crate::spec::{
    AutomaticTablesError, ColumnSource, DerivedFrom, ReservedTable, Spec, TableDef, TableKind,
    TableSet, table_schema,
};
use crate::spec_load::{Builtin, LoopNameClash, SpecError, TableDefError, Version};
use crate::value::ColumnType;
use crate::vocabulary::{Phi, Pick};

/// The names, separated by spaces.
fn joined<'a>(names: impl Iterator<Item = &'a str>) -> String {
    names.collect::<Vec<_>>().join(" ")
}

fn names(tables: &[TableDef]) -> String {
    joined(tables.iter().map(|table| table.name.as_str()))
}

fn columns(table: &TableDef) -> String {
    joined(table.columns.iter().map(|(name, _)| name.as_str()))
}

/// The automatic tables anchored on loops, not on a segment.
fn loop_tables(spec: &Spec) -> Vec<TableDef> {
    let automatic = spec.automatic_tables().unwrap().iter();
    automatic
        .filter(|table| table.kind == TableKind::Automatic && table.segment.is_none())
        .cloned()
        .collect()
}

fn automatic<'s>(spec: &'s Spec, name: &str) -> &'s TableDef {
    spec.table_in(TableSet::All, name).unwrap().unwrap()
}

/// The names of the tables above `name`, outermost first.
fn ancestors(spec: &Spec, name: &str) -> String {
    let all = spec.tables_of(TableSet::All).unwrap();
    joined(
        automatic(spec, name)
            .ancestors
            .iter()
            .map(|&above| all[above].name.as_str()),
    )
}

#[test]
fn each_loop_that_repeats_gets_an_automatic_table() {
    let spec = spec();
    assert_eq!(names(&loop_tables(&spec)), "claim head line note");
    for table in spec.automatic_tables().unwrap() {
        assert_eq!(table.kind, TableKind::Automatic);
        assert_eq!(table.reference, table.name);
    }
    assert_eq!(names(spec.tables()), "adjustments claims heads lines edges");
    assert_eq!(spec.tables_of(TableSet::All).unwrap().len(), 15);
}

#[test]
fn each_segment_that_repeats_gets_a_table() {
    let spec = spec();
    assert_eq!(
        names(spec.automatic_tables().unwrap()),
        "claim claim_aj claim_dt claim_rf head head_zz line line_aj line_dt note"
    );
    let claim_aj = automatic(&spec, "claim_aj");
    assert_eq!(claim_aj.segment.as_deref(), Some(&b"AJ"[..]));
    assert_eq!(claim_aj.occurrence.as_deref(), Some("aj"));
    assert_eq!(columns(claim_aj), "aj01 aj02 aj03 aj04 aj05");
    assert_eq!(ancestors(&spec, "claim_aj"), "head claim");
    assert_eq!(ancestors(&spec, "line_aj"), "head claim line");
    let built = |transaction| &Builtin::find(transaction, Version::V5010).unwrap().spec;
    // Each count includes the `parties` and `party_ids` tables, since both
    // mark their parties.
    for (transaction, count, name) in [
        ("837", 53, "1000A_submitter_edi_contact_information"),
        ("835", 27, "2100_claim_adjustment"),
    ] {
        let spec = built(transaction);
        assert_eq!(
            spec.automatic_tables().unwrap().len(),
            count,
            "{transaction}"
        );
        assert!(automatic(spec, name).occurrence.is_some(), "{name}");
    }
}

#[test]
fn an_automatic_table_reads_each_element_of_its_occurrences() {
    let spec = spec();
    let claim = automatic(&spec, "claim");
    assert_eq!(
        columns(claim),
        "cl_cl01 cl_cl02 cl_cl03 cl_cl04_01 cl_cl04_02"
    );
    assert_eq!(
        claim.columns[0].1,
        ColumnSource::Element {
            loop_id: None,
            segment: b"CL".to_vec(),
            conditions: vec![],
            occurrence: Some("cl".into()),
            pick: Pick::First,
            element: 1,
            component: None,
        }
    );
    assert_eq!(columns(automatic(&spec, "head")), "hd_hd01");
    assert!(automatic(&spec, "note").columns.is_empty());
    assert_eq!(ancestors(&spec, "claim"), "head");
    assert_eq!(ancestors(&spec, "line"), "head claim");
}

#[test]
fn an_automatic_table_skips_occurrences_that_repeat() {
    let spec = spec();
    let claim = automatic(&spec, "claim");
    let repeated = (claim.columns.iter())
        .find(|(name, _)| ["dt_", "aj_", "rf_"].iter().any(|p| name.starts_with(p)));
    assert_eq!(repeated, None);
}

const FLATTENED: &str = r#"{"name":"t","loops":{
    "top":{"trigger":{"segment":"ST"},"end":"SE"},
    "claim":{"parent":"top","trigger":{"segment":"CL"},
        "occurrences":{"claim_information":{"segment":"CL","pos":10,"max":1}}},
    "payer":{"parent":"claim","trigger":{"segment":"NM"},"max":1,
        "occurrences":{"payer_name":{"segment":"NM","pos":20,"max":1},
            "payer_address":{"segment":"N3","pos":30,"max":1}}}
},"segments":{
    "CL":{"elements":{"1":{"name":"id","type":"AN"}}},
    "NM":{"elements":{"1":{"name":"kind","type":"ID"},"2":{"name":"name","type":"AN"}}},
    "N3":{"elements":{"1":{"name":"street","type":"AN"}}}
}}"#;

#[test]
fn a_loop_that_appears_at_most_once_is_flattened_into_the_table_above() {
    let spec = Spec::from_json(FLATTENED).unwrap();
    assert_eq!(names(&loop_tables(&spec)), "claim top");
    let claim = automatic(&spec, "claim");
    assert_eq!(
        columns(claim),
        "claim_information_cl01 payer_name_nm01 payer_name_nm02 payer_address_n301"
    );
    let Some(ColumnSource::Element {
        loop_id,
        occurrence,
        ..
    }) = claim.column("payer_name_nm01")
    else {
        panic!("payer_name_nm01 reads an element");
    };
    assert_eq!(*loop_id, spec.loop_id("payer"));
    assert_eq!(occurrence.as_deref(), Some("payer_name"));
}

#[test]
fn a_claim_under_two_parents_refers_to_both_levels_above() {
    let spec = two_parents();
    assert_eq!(names(&loop_tables(&spec)), "a b c claim line top");
    assert_eq!(ancestors(&spec, "claim"), "top a b c");
    assert_eq!(ancestors(&spec, "line"), "top a b c claim");
}

#[test]
fn the_built_ins_derive_their_loop_tables() {
    let built = |transaction| &Builtin::find(transaction, Version::V5010).unwrap().spec;
    let professional = built("837");
    assert_eq!(
        names(&loop_tables(professional)),
        "2000A 2000B 2000C 2300 2310A 2320 2330C 2400 2420F 2430 2440 group interchange transaction"
    );
    let envelope = "interchange group transaction 2000A 2000B 2000C";
    assert_eq!(ancestors(professional, "2300"), envelope);
    assert_eq!(ancestors(professional, "2400"), format!("{envelope} 2300"));
    let count = |spec: &Spec, name| automatic(spec, name).columns.len();
    assert_eq!(count(professional, "2300"), 576);
    assert_eq!(count(professional, "2000B"), 101);
    assert_eq!(count(professional, "transaction"), 33);
    assert_eq!(names(professional.tables()), "edges");

    let remittance = built("835");
    assert_eq!(
        names(&loop_tables(remittance)),
        "2000 2100 2110 group interchange transaction"
    );
    assert_eq!(count(remittance, "2100"), 143);
    assert_eq!(count(remittance, "transaction"), 124);
    assert_eq!(count(remittance, "2110"), 30);
    assert_eq!(
        names(remittance.tables()),
        "adjustments claims payments provider_adjustments services edges"
    );
}

#[test]
fn automatic_columns_are_flagged_for_the_mask() {
    let spec = spec();
    let claim = automatic(&spec, "claim");
    assert_eq!(claim.phi(0), Some(Phi::Id));
    assert_eq!(claim.phi(1), Some(Phi::Id));
    assert!(spec.masks_anything());
    let remittance = &Builtin::find("835", Version::V5010).unwrap().spec;
    assert!(remittance.masks_anything());
}

#[test]
fn the_automatic_tables_are_derived_when_first_asked_for() {
    let spec = spec();
    assert!(spec.every.get().is_none());
    assert_eq!(spec.tables().len(), 5);
    assert!(spec.every.get().is_none());
    assert_eq!(spec.automatic_tables().unwrap().len(), 10);
    assert!(spec.every.get().is_some());
}

#[test]
fn a_column_named_like_a_reference_above_is_refused_when_asked_for() {
    let json = r#"{"name":"t","loops":{
        "c_cc01":{"trigger":{"segment":"ST"}},
        "c":{"parent":"c_cc01","trigger":{"segment":"CC"},"occurrences":{"c":{"segment":"CC","pos":1}}}
    },"segments":{"CC":{"elements":{"1":{"name":"a","type":"AN"}}}}}"#;
    let spec = Spec::from_json(json).unwrap();
    let refused = AutomaticTablesError::ReservedName {
        table: "c".into(),
        column: "c_cc01".into(),
    };
    assert_eq!(spec.tables_of(TableSet::All), Err(refused.clone()));
    assert_eq!(spec.automatic_tables(), Err(refused));
}

#[test]
fn a_declared_table_named_like_an_automatic_one_is_refused_when_asked_for() {
    let spec = two_parents_with(r#","tables":{"claim":{"loops":["line"]}}"#);
    let name = "claim".to_string();
    let refused = AutomaticTablesError::NameOfAutomaticTable { name };
    assert_eq!(spec.tables_of(TableSet::All), Err(refused));
    assert_eq!(spec.table("claim").map(|table| table.loops.len()), Some(2));
}

#[test]
fn a_column_name_derived_twice_is_refused_with_both_origins() {
    let json = FLATTENED
        .replace(r#""NM"},"max""#, r#""NM","where":{"1":"PR"}},"max""#)
        .replace(
            r#""claim_information":"#,
            r#""name":{"segment":"NM","pos":15,"max":1},"claim_information":"#,
        )
        .replace(
            r#""payer_name":{"segment":"NM","pos":20,"max":1}"#,
            r#""payer_name":{"segment":"NM","pos":20,"max":1,"qualifier":{"element":1,"codes":["PR"]}},
                "name":{"segment":"NM","pos":40,"max":1,"qualifier":{"element":1,"codes":["XX"]}}"#,
        );
    let spec = Spec::from_json(&json).unwrap();
    let from = |loop_name: &str| {
        Box::new(DerivedFrom::Occurrence {
            loop_name: loop_name.into(),
            occurrence: "name".into(),
        })
    };
    let refused = AutomaticTablesError::DerivedTwice {
        table: "claim".into(),
        name: "name_nm01".into(),
        first: from("claim"),
        second: from("payer"),
    };
    assert_eq!(spec.automatic_tables(), Err(refused));
}

#[test]
fn a_segment_table_named_like_a_loop_table_is_refused_with_both_origins() {
    let json = r#"{"name":"t","loops":{
        "top":{"trigger":{"segment":"ST"},"end":"SE"},
        "c":{"parent":"top","trigger":{"segment":"CL"},
            "occurrences":{"cl":{"segment":"CL","pos":1},"aj":{"segment":"AJ","pos":2}}},
        "c_aj":{"parent":"top","trigger":{"segment":"AK"}}
    }}"#;
    let spec = Spec::from_json(json).unwrap();
    let refused = AutomaticTablesError::TableNamedTwice {
        name: "c_aj".into(),
        first: Box::new(DerivedFrom::Occurrence {
            loop_name: "c".into(),
            occurrence: "aj".into(),
        }),
        second: Box::new(DerivedFrom::Loop {
            name: "c_aj".into(),
        }),
    };
    assert_eq!(spec.automatic_tables(), Err(refused));
}

#[test]
fn a_loop_named_like_an_automatic_column_edges_or_a_reserved_table_is_refused_at_load() {
    let cases = [
        ("edges", LoopNameClash::EdgesTable),
        ("row", LoopNameClash::AutomaticColumn),
        (
            "diagnostics",
            LoopNameClash::ReservedTable(ReservedTable::Diagnostics),
        ),
        (
            "segments",
            LoopNameClash::ReservedTable(ReservedTable::Segments),
        ),
        ("*", LoopNameClash::ReservedTable(ReservedTable::Every)),
    ];
    for (loop_name, clash) in cases {
        let json =
            format!(r#"{{"name":"t","loops":{{"{loop_name}":{{"trigger":{{"segment":"ST"}}}}}}}}"#);
        let error = Spec::from_json(&json).unwrap_err();
        let SpecError::BadTable {
            table,
            column,
            reason,
        } = error
        else {
            panic!("not a table error: {error}");
        };
        let reason_expected = TableDefError::ReservedLoopName {
            loop_name: loop_name.into(),
            clash,
        };
        assert_eq!(
            (table.as_str(), column, reason),
            (loop_name, None, reason_expected)
        );
    }
}

/// Loop `a` on `HDR`, loop `b` under it opening on an `NM1` marked as a
/// party when `mark` marks it, with `extra` written into the spec's
/// top-level map.
fn parties_json(mark: &str, extra: &str) -> String {
    let json = r#"{"name":"t","loops":{
        "a":{"trigger":{"segment":"HDR"}},
        "b":{"parent":"a","trigger":{"segment":"NM1"},
            "occurrences":{"name":{"segment":"NM1","pos":1MARK}}}
    },"segments":{"NM1":{"elements":{"1":{"name":"entity","type":"ID"}}}},
    "blocks":{"party":{"forms":{"NM1":{"entity_code":"1"}},
        "roles":{"QC":{"name":"patient"}}}}EXTRA}"#;
    json.replace("MARK", mark).replace("EXTRA", extra)
}

fn parties_spec(mark: &str, extra: &str) -> Spec {
    Spec::from_json(&parties_json(mark, extra)).unwrap()
}

const MARKED: &str = r#","block":"party""#;

#[test]
fn a_spec_that_marks_a_party_has_parties_then_party_ids_last() {
    let spec = parties_spec(MARKED, "");
    let every = spec.tables_of(TableSet::All).unwrap();
    let last: Vec<_> = (every[every.len() - 2..].iter())
        .map(|table| (table.name.as_str(), table.kind))
        .collect();
    assert_eq!(
        last,
        [
            ("parties", TableKind::Parties),
            ("party_ids", TableKind::PartyIds)
        ]
    );
    assert!(spec.table("parties").is_none());
    assert!(spec.table("party_ids").is_none());
}

#[test]
fn a_spec_that_marks_no_party_has_no_parties_table() {
    let spec = parties_spec("", "");
    for set in [TableSet::Declared, TableSet::All] {
        for name in ["parties", "party_ids"] {
            assert!(spec.table_in(set, name).unwrap().is_none(), "{set:?}");
        }
    }
}

#[test]
fn the_parties_table_has_its_twelve_columns() {
    let spec = parties_spec(MARKED, "");
    let table = spec.table_in(TableSet::All, "parties").unwrap().unwrap();
    let schema = table_schema(&spec, table);
    let columns: Vec<(&str, ColumnType)> = (schema.columns.iter())
        .map(|column| (column.name.as_str(), column.kind.scalar().unwrap()))
        .collect();
    let (text, integer) = (ColumnType::Binary, ColumnType::Int64 { scale: 0 });
    assert_eq!(
        columns,
        [
            ("loop", text),
            ("row", integer),
            ("function", text),
            ("of_loop", text),
            ("of_row", integer),
            ("entity_code", text),
            ("role", text),
            ("name", text),
            ("first_name", text),
            ("id_qualifier", text),
            ("id_kind", text),
            ("id", text),
        ]
    );
}

#[test]
fn the_party_ids_table_has_its_six_columns() {
    let spec = parties_spec(MARKED, "");
    let table = spec.table_in(TableSet::All, "party_ids").unwrap().unwrap();
    let columns = table_schema(&spec, table).columns;
    let names: Vec<&str> = columns.iter().map(|column| column.name.as_str()).collect();
    assert_eq!(
        names,
        ["loop", "row", "function", "id_qualifier", "id_kind", "id"]
    );
    let kinds: Vec<ColumnType> = columns
        .iter()
        .map(|column| column.kind.scalar().unwrap())
        .collect();
    let (text, integer) = (ColumnType::Binary, ColumnType::Int64 { scale: 0 });
    assert_eq!(kinds, [text, integer, text, text, text, text]);
}

#[test]
fn a_declared_table_named_party_ids_clashes_when_the_spec_marks_a_party() {
    let spec = parties_spec(MARKED, r#","tables":{"party_ids":{"loops":["b"]}}"#);
    let err = spec.tables_of(TableSet::All).unwrap_err();
    assert_eq!(
        err.to_string(),
        "table \"party_ids\": the name \"party_ids\" is taken by the automatic table the occurrences marked as block \"party\" give; choose another name"
    );
}

#[test]
fn a_declared_table_named_parties_clashes_when_the_spec_marks_a_party() {
    let spec = parties_spec(MARKED, r#","tables":{"parties":{"loops":["b"]}}"#);
    let err = spec.tables_of(TableSet::All).unwrap_err();
    assert_eq!(
        err.to_string(),
        "table \"parties\": the name \"parties\" is taken by the automatic table the occurrences marked as block \"party\" give; choose another name"
    );
    assert_eq!(
        spec.table("parties").map(|table| table.loops.len()),
        Some(1)
    );
}

#[test]
fn a_loop_named_parties_clashes_when_the_spec_marks_a_party() {
    let json = parties_json(MARKED, "").replace(r#""b":"#, r#""parties":"#);
    let spec = Spec::from_json(&json).unwrap();
    let err = spec.automatic_tables().unwrap_err();
    assert_eq!(
        err.to_string(),
        "automatic table \"parties\": the table name \"parties\" is derived from loop \"parties\" and from the occurrences marked as block \"party\"; rename one of them"
    );
}
