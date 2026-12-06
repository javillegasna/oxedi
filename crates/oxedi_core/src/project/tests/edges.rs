//! The `edges` table: one row per loop instance that opens inside another.

use super::{delimiters, project, rows, spec, stream};
use crate::column::Tables;
use crate::engine::{Instance, InstanceId, LoopEngine};
use crate::project::Projector;
use crate::spec::test_support::two_parents;
use crate::spec::{LoopId, Spec};
use crate::spec_load::derivation;

/// The rows of the `edges` table, without its header.
fn edges_of(tables: &Tables) -> Vec<String> {
    rows(tables, "edges").split_off(1)
}

const CLAIMS: &str =
    "HD*B1~CL*C1*1~AJ*CO*45*10~LN*L1~AJ*PR*1*2~LN*L2~CL*C2*2~LN*L3~AJ*OA*3*4*5*6~TR~";

fn claims_edges() -> Vec<&'static str> {
    vec![
        "claim | 1 | head | 1 | nesting",
        "line | 1 | claim | 1 | nesting",
        "line | 2 | claim | 1 | nesting",
        "claim | 2 | head | 1 | nesting",
        "line | 3 | claim | 2 | nesting",
    ]
}

/// The tables a projector keeping only `names` fills from `input`.
fn project_kept(spec: &Spec, names: &[&str], input: &str) -> Tables {
    let mut projector = Projector::with_tables(spec, &delimiters(), names, derivation()).unwrap();
    stream(&mut LoopEngine::new(spec), &mut projector, input)
}

#[test]
fn each_instance_names_the_instance_it_opened_in() {
    let (tables, _) = project(&spec(), CLAIMS);
    assert_eq!(
        rows(&tables, "edges")[0],
        "child_loop | child_ordinal | parent_loop | parent_ordinal | kind"
    );
    assert_eq!(edges_of(&tables), claims_edges());
}

#[test]
fn a_claim_under_two_parents_names_the_one_it_sits_in() {
    let (tables, _) = project(&two_parents(), "ST~AA~BB~CM~LN~CC~CM~LN~LN~BB~CM~SE~");
    assert_eq!(
        edges_of(&tables),
        vec![
            "a | 1 | top | 1 | nesting",
            "b | 1 | a | 1 | nesting",
            "claim | 1 | b | 1 | nesting",
            "line | 1 | claim | 1 | nesting",
            "c | 1 | b | 1 | nesting",
            "claim | 2 | c | 1 | nesting",
            "line | 2 | claim | 2 | nesting",
            "line | 3 | claim | 2 | nesting",
            "b | 2 | a | 1 | nesting",
            "claim | 3 | b | 2 | nesting",
        ]
    );
}

#[test]
fn a_projector_keeps_edges_only_when_asked() {
    let spec = spec();
    let lines = project_kept(&spec, &["lines"], CLAIMS);
    assert!(lines.get("edges").is_none());
    let edges = project_kept(&spec, &["edges"], CLAIMS);
    let names: Vec<&str> = edges.iter().map(|table| table.name()).collect();
    assert_eq!(names, vec!["edges"]);
    assert_eq!(edges_of(&edges), claims_edges());
}

#[test]
fn a_second_stream_starts_its_edges_over() {
    let spec = spec();
    let mut engine = LoopEngine::new(&spec);
    let mut projector = Projector::new(&spec, &delimiters());
    // Each stream leaves its loops open, so `finish` is what closes them.
    let first = stream(
        &mut engine,
        &mut projector,
        "HD*B1~CL*C1*1~LN*L1~CL*C2*2~LN*L2~",
    );
    let second = stream(&mut engine, &mut projector, "HD*B9~CL*C9*9~LN*L9~");
    assert_eq!(first.get("edges").unwrap().len(), 4);
    assert_eq!(
        edges_of(&second),
        vec![
            "claim | 1 | head | 1 | nesting",
            "line | 1 | claim | 1 | nesting"
        ]
    );
}

#[test]
fn an_edge_row_its_table_refuses_is_reported_as_dropped() {
    let spec = spec();
    let at = |index: usize, loop_id: LoopId, parent: Option<InstanceId>| Instance {
        id: InstanceId::at(index),
        loop_id,
        ordinal_in_stream: 1,
        parent,
    };
    let head = at(0, spec.loop_id("head").unwrap(), None);
    // A loop id past the spec's loops, as only an engine over another spec
    // gives: its code is not in the edges table's list of loop names.
    let foreign = at(1, LoopId(spec.loops().len()), Some(head.id));
    let mut projector = Projector::new(&spec, &delimiters());
    projector.edge_opened(&head, 0);
    projector.edge_opened(&foreign, 3);
    let found: Vec<String> = projector
        .diagnostics()
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(
        found,
        vec![
            "SNIP 2 · a row of table \"edges\" was not stored: column \"child_loop\" refused its value; project only the events of an engine over the projector's own spec · segment #3 · at the root · datum \"\""
        ]
    );
    assert_eq!(edges_of(&projector.take_tables()), Vec::<String>::new());
}
