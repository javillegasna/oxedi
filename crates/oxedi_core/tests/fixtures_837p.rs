//! The 837P fixtures read byte for byte under the built-in they declare: every
//! input byte lands in exactly one segment's `raw`, every segment writes back as
//! it reads, the engine captures every segment once with nothing unmatched or
//! implicit, the loop tree gives the file back in order, and a claim under a
//! patient sits under the patient.

mod common;

use oxedi_core::{
    delimiters::Delimiters,
    engine::Event,
    spec::Spec,
    tokenizer::Tokenizer,
    tree::{LoopTree, Node, NodeId},
    trivia::is_trivia,
};

#[test]
fn every_837p_fixture_is_its_segments_raw_joined() {
    for (name, bytes, delims) in common::fixtures_837p() {
        let segments: Vec<_> = Tokenizer::with_delimiters(&bytes, delims).collect();
        assert_eq!(common::concat_raw(&segments), bytes, "{name}");
    }
}

#[test]
fn every_837p_segment_writes_back_as_it_reads() {
    for (name, bytes, delims) in common::fixtures_837p() {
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
    for (name, bytes, delims) in common::fixtures_837p() {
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
    for (name, bytes, delims) in common::fixtures_837p() {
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
