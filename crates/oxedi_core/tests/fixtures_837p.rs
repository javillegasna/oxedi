//! The 837P fixtures read byte for byte under the built-in they declare: every
//! input byte lands in exactly one segment's `raw`, every segment writes back as
//! it reads, the engine captures every segment once with nothing unmatched or
//! implicit, the loop tree gives the file back in order, and a claim under a
//! patient sits under the patient.

mod common;

use oxedi_core::{
    delimiters::Delimiters,
    diagnostic::{Diagnostic, ParentFault, Rule},
    engine::Event,
    spec::Spec,
    tokenizer::Tokenizer,
    tree::{LoopTree, Node, NodeId},
    trivia::is_trivia,
};

#[test]
fn every_837p_fixture_is_its_segments_raw_joined() {
    for (name, bytes, delims) in common::fixtures_837p_all() {
        let segments: Vec<_> = Tokenizer::with_delimiters(&bytes, delims).collect();
        assert_eq!(common::concat_raw(&segments), bytes, "{name}");
    }
}

#[test]
fn every_837p_segment_writes_back_as_it_reads() {
    for (name, bytes, delims) in common::fixtures_837p_all() {
        for segment in Tokenizer::with_delimiters(&bytes, delims).filter(|s| !s.is_empty()) {
            let mut written = Vec::new();
            segment
                .write_to(&delims, &mut written)
                .unwrap_or_else(|e| panic!("{name} segment #{}: {e}", segment.index));
            let body = segment.raw.iter().position(|&b| !is_trivia(b)).unwrap_or(0);
            assert_eq!(
                written,
                &segment.raw[body..],
                "{name} segment #{}",
                segment.index
            );
        }
    }
}

#[test]
fn every_837p_segment_is_captured_once_with_no_unmatched_or_implicit_loop() {
    for (name, bytes, delims) in common::fixtures_837p_all() {
        let spec = common::builtin_837p(name, &bytes, delims);
        let segments: Vec<_> = Tokenizer::with_delimiters(&bytes, delims).collect();
        let mut seen = vec![0usize; segments.len()];
        let (mut unmatched, mut implicit, mut opens, mut closes) = (0, 0, 0, 0);
        for event in common::run_engine(spec, segments.iter().cloned()) {
            match event {
                Event::LoopOpened { implicit: true, .. } => {
                    implicit += 1;
                    opens += 1;
                }
                Event::LoopOpened { .. } => opens += 1,
                Event::LoopClosed { .. } => closes += 1,
                Event::Unmatched { .. } => unmatched += 1,
                Event::Captured { segment, .. } | Event::Empty { segment } => {
                    seen[segment] += 1;
                }
            }
        }
        let not_once: Vec<_> = (seen.iter().enumerate())
            .filter(|&(_, &n)| n != 1)
            .collect();
        assert!(
            not_once.is_empty(),
            "{name}: (segment, times) not captured exactly once: {not_once:?}"
        );
        assert_eq!((unmatched, implicit), (0, 0), "{name}: unmatched, implicit");
        assert_eq!(opens, closes, "{name}: opens and closes balance");
    }
}

/// The segments `node` and the nodes under it hold, in the order the walk
/// meets them: each child's segments go where the segment that opened it
/// stands among its parent's own, so a trailer after a loop's children comes
/// after them.
fn held_in_order(tree: &LoopTree, node: NodeId, into: &mut Vec<usize>) {
    let node = tree.node(node);
    let mut own: Vec<usize> = node
        .segments
        .iter()
        .chain(&node.unmatched)
        .copied()
        .collect();
    own.sort_unstable();
    let mut children = node.children.iter().copied().peekable();
    for at in own {
        while let Some(child) = children.next_if(|&c| tree.node(c).opened_by < Some(at)) {
            held_in_order(tree, child, into);
        }
        into.push(at);
    }
    for child in children {
        held_in_order(tree, child, into);
    }
}

#[test]
fn the_loop_tree_gives_every_837p_segment_back_in_order() {
    for (name, bytes, delims) in common::fixtures_837p_all() {
        let spec = common::builtin_837p(name, &bytes, delims);
        let segments: Vec<_> = Tokenizer::with_delimiters(&bytes, delims).collect();
        let tree = LoopTree::build(spec, segments.iter().cloned());
        let mut held = Vec::new();
        held_in_order(&tree, tree.root(), &mut held);
        let with_content: Vec<usize> = (segments.iter())
            .filter(|s| !s.is_empty())
            .map(|s| s.index)
            .collect();
        assert_eq!(
            held, with_content,
            "{name}: each segment with content in one node, the walk in stream order"
        );
    }
}

#[test]
fn every_837p_fixture_reads_with_no_diagnostic() {
    for (name, bytes, delims) in common::fixtures_837p() {
        let spec = common::builtin_837p(name, &bytes, delims);
        let (_, diagnostics) = common::process(spec, &bytes, delims, None);
        let texts: Vec<String> = diagnostics.iter().map(ToString::to_string).collect();
        assert!(texts.is_empty(), "{name}: {texts:#?}");
    }
}

/// The loop names from the outermost instance down to `node`.
fn lineage_names<'s>(spec: &'s Spec, tree: &LoopTree, node: &Node) -> Vec<&'s str> {
    let mut names = Vec::new();
    let mut at = Some(node);
    while let Some(node) = at {
        names.extend(node.loop_id.map(|loop_id| spec.loop_name(loop_id)));
        at = node.parent.map(|parent| tree.node(parent));
    }
    names.reverse();
    names
}

#[test]
fn a_claim_under_a_patient_sits_under_the_patient() {
    let name = "patient_claims.837";
    let bytes = common::load_fixture_837p(name);
    let delims = Delimiters::from_isa(&bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
    let spec = common::builtin_837p(name, &bytes, delims);
    let tree = LoopTree::build(spec, Tokenizer::with_delimiters(&bytes, delims));
    let claims: Vec<Vec<&str>> = (tree.nodes().iter())
        .filter(|node| node.loop_id.is_some_and(|id| spec.loop_name(id) == "2300"))
        .map(|node| lineage_names(spec, &tree, node))
        .collect();
    assert_eq!(claims.len(), 2, "{name}: two claims, one per patient");
    for lineage in &claims {
        assert!(
            lineage.ends_with(&["2000B", "2000C", "2300"]),
            "{name}: a claim's lineage {lineage:?}"
        );
    }
}

/// What a hierarchy diagnostic says, as `(ordinal of its transaction, text)`: the fault and the
/// level it names, or the id it expected and the one its datum holds as written.
fn hierarchy_fault(diagnostic: &Diagnostic) -> (usize, String) {
    let transaction = (diagnostic.path.iter())
        .find(|at| at.name == "transaction")
        .map_or(0, |at| at.ordinal);
    let nested_under = |fault: &str, under: &oxedi_core::diagnostic::ParentLevel| {
        format!("{fault} under {}#{}", under.loop_name, under.ordinal)
    };
    let said = match &diagnostic.rule {
        Rule::HierarchyParentMismatch { fault, .. } => match fault {
            ParentFault::OnTopLevel => "OnTopLevel".to_string(),
            ParentFault::NoEarlierLevel { under } => nested_under("NoEarlierLevel", under),
            ParentFault::NotEnclosing { under } => nested_under("NotEnclosing", under),
            other => panic!("a parent fault this test does not know: {other:?}"),
        },
        Rule::HierarchyIdOutOfSequence { expected, .. } => format!(
            "expected {expected} found {}",
            String::from_utf8_lossy(&diagnostic.datum)
        ),
        other => panic!("not a hierarchy diagnostic: {other:?}"),
    };
    (transaction, said)
}

#[test]
fn the_hierarchy_faults_read_with_their_diagnostics() {
    let name = "hierarchy_faults.837";
    let bytes = common::load_fixture_837p(name);
    let delims = Delimiters::from_isa(&bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
    let spec = common::builtin_837p(name, &bytes, delims);
    let (_, diagnostics) = common::process(spec, &bytes, delims, None);
    let kinds: Vec<&str> = diagnostics.iter().map(|d| d.rule.kind()).collect();
    assert!(
        kinds.iter().all(|kind| kind.starts_with("Hierarchy")),
        "{name}: a diagnostic that is not about the hierarchy: {kinds:?}"
    );
    let found: Vec<(usize, String)> = diagnostics.iter().map(hierarchy_fault).collect();
    let expected: Vec<(usize, &str)> = vec![
        (1, "NoEarlierLevel under 2000A#1"),
        (2, "NotEnclosing under 2000B#4"),
        (3, "NotEnclosing under 2000A#3"),
        (4, "NotEnclosing under 2000B#7"),
        (5, "expected 4 found 5"),
        (6, "expected 4 found A"),
        (7, "expected 1 found 3"),
        (7, "expected 2 found 4"),
        (7, "expected 3 found 5"),
        (8, "expected 4 found 5"),
        (8, "expected 5 found 6"),
        (9, "OnTopLevel"),
    ];
    assert_eq!(
        found,
        expected
            .into_iter()
            .map(|(at, said)| (at, said.to_string()))
            .collect::<Vec<_>>(),
        "{name}: the faults per transaction ordinal"
    );
    let golden = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden/837p")
        .join(format!("{name}.diagnostics.txt"));
    let rendered = common::diagnostics_text(spec, &bytes, delims);
    assert_eq!(
        rendered,
        std::fs::read_to_string(&golden).unwrap_or_else(|e| panic!("{}: {e}", golden.display())),
        "{name}: the rendered diagnostics against {}",
        golden.display()
    );
}
