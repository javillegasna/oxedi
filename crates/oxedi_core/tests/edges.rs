//! The `edges` table of whole files: a claim of the 837P names the level it
//! sits under, ordinals keep counting across interchanges and transactions,
//! and a batch carries the edges of the instances that opened in it.

mod common;

use std::sync::Arc;

use common::Edge;
use oxedi_core::api::{BatchBy, Batches, DelimiterChoice, SpecChoice};
use oxedi_core::{
    column::{Cell, Tables},
    document::Document,
    process::Processor,
    spec::Spec,
    spec_load::Builtin,
    tree::LoopTree,
};

/// The edges of the 837P fixture `name`, read under the built-in it declares.
fn edges_of_837p(name: &str) -> Vec<Edge> {
    let bytes = common::load_fixture_837p(name);
    let document = Document::parse(bytes.as_slice()).unwrap();
    let spec = common::builtin_837p(name, &bytes, *document.delimiters());
    common::edges(&Processor::run(spec, &document, None).0)
}

/// The edges whose child loop is `child`, as `(child, ordinal, parent,
/// ordinal)`; fails unless each is of kind `nesting`.
fn children<'e>(edges: &'e [Edge], child: &str) -> Vec<(&'e str, i64, &'e str, i64)> {
    edges
        .iter()
        .filter(|edge| edge.0 == child)
        .map(|(loop_, ordinal, parent, at, kind)| {
            assert_eq!(kind, "nesting", "{loop_} {ordinal}");
            (loop_.as_str(), *ordinal, parent.as_str(), *at)
        })
        .collect()
}

#[test]
fn claims_name_the_level_they_sit_under() {
    let edges = edges_of_837p("two_subscribers.837");
    assert!(edges.iter().all(|edge| edge.4 == "nesting"), "{edges:?}");
    assert_eq!(
        children(&edges, "2300"),
        [
            ("2300", 1, "2000B", 1),
            ("2300", 2, "2000C", 1),
            ("2300", 3, "2000B", 2)
        ]
    );
    assert_eq!(children(&edges, "2000C"), [("2000C", 1, "2000B", 1)]);
    assert_eq!(
        children(&edges, "2400"),
        [
            ("2400", 1, "2300", 1),
            ("2400", 2, "2300", 2),
            ("2400", 3, "2300", 3)
        ]
    );

    let edges = edges_of_837p("patient_claims.837");
    assert_eq!(
        children(&edges, "2300"),
        [("2300", 1, "2000C", 1), ("2300", 2, "2000C", 2)]
    );
    assert_eq!(
        children(&edges, "2400"),
        [
            ("2400", 1, "2300", 1),
            ("2400", 2, "2300", 2),
            ("2400", 3, "2300", 2)
        ]
    );
}

#[test]
fn ordinals_run_across_interchanges_and_transactions() {
    let name = "two_transactions.837";
    let once = common::load_fixture_837p(name);
    let bytes = [once.clone(), once].concat();
    let document = Document::parse(bytes.as_slice()).unwrap();
    let spec = common::builtin_837p(name, &bytes, *document.delimiters());
    let edges = common::edges(&Processor::run(spec, &document, None).0);

    let edge = |child: &str, ordinal, parent: &str, at| -> Edge {
        (child.into(), ordinal, parent.into(), at, "nesting".into())
    };
    for expected in [
        edge("group", 2, "interchange", 2),
        edge("transaction", 3, "group", 2),
        edge("transaction", 4, "group", 2),
        edge("2000A", 3, "transaction", 3),
        edge("2300", 3, "2000B", 3),
        edge("2300", 4, "2000C", 2),
    ] {
        assert!(edges.contains(&expected), "{expected:?} in {edges:?}");
    }
    assert!(children(&edges, "interchange").is_empty(), "{edges:?}");
    // Every node of the tree but its virtual root is a loop instance, and
    // each instance but the two interchanges has its parent's edge.
    let instances = LoopTree::build(spec, document.segments()).node_count() - 1;
    assert_eq!(edges.len(), instances - 2);
}

/// The index of the batch whose `edges` hold the instance `child`.
fn batch_of(batches: &[Tables], (child, ordinal): (&str, i64)) -> usize {
    batches
        .iter()
        .position(|tables| {
            common::edges(tables)
                .iter()
                .any(|edge| edge.0 == child && edge.1 == ordinal)
        })
        .unwrap_or_else(|| panic!("no batch holds the edge of {child} {ordinal}"))
}

/// Whether the `claims` table of `tables` has a row whose claim id is `id`.
fn holds_claim(tables: &Tables, id: &[u8]) -> bool {
    let claim_ids = tables.get("claims").and_then(|t| t.column("claim_id"));
    claim_ids.is_some_and(|data| (0..data.len()).any(|row| data.get(row) == Some(Cell::Binary(id))))
}

#[test]
fn an_edge_whose_parent_opened_in_an_earlier_batch_comes_with_its_child() {
    let bytes = common::load_fixture("multi_claim_sample.txt");
    let batches: Vec<Tables> = Batches::<Arc<Spec>>::new(
        &bytes,
        SpecChoice::Declared,
        DelimiterChoice::FromHeader,
        &BatchBy::Loop("2110".into()),
        None,
    )
    .unwrap()
    .map(|batch| batch.tables)
    .collect();

    let line = batch_of(&batches, ("2110", 5));
    assert_eq!(line, batch_of(&batches, ("2100", 2)) + 1);
    let claim = batches
        .iter()
        .position(|tables| holds_claim(tables, b"44455666610"))
        .expect("a batch holds the second claim");
    assert!(
        claim > line,
        "claim in batch {claim}, its last line's edge in {line}"
    );

    let document = Document::parse(bytes.as_slice()).unwrap();
    let spec = &Builtin::select(document.segments()).spec;
    let whole = common::edges(&Processor::run(spec, &document, None).0);
    let joined: Vec<Edge> = batches.iter().flat_map(common::edges).collect();
    assert_eq!(joined, whole);
}
