//! A compiled block: the segments that carry one idea, where each concept
//! sits in each, and the codes the block reads.

use std::collections::BTreeMap;

/// A block as the spec compiled it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockDef {
    /// The block's name, the key it has under `blocks`.
    pub name: String,
    /// The segments the block takes, sorted by segment id.
    pub forms: Vec<BlockForm>,
    /// The segment that holds the block's extra ids, when it has one.
    pub ids: Option<BlockIds>,
    /// The entity codes the block names, by code.
    pub roles: BTreeMap<String, CodeName>,
    /// The id qualifiers the block names, by qualifier.
    pub id_kinds: BTreeMap<String, CodeName>,
}

/// One segment a block takes and where it holds each concept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockForm {
    /// The segment id.
    pub segment: Vec<u8>,
    /// The concepts the segment holds, sorted by name.
    pub concepts: Vec<BlockConcept>,
}

/// A concept and where a segment holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockConcept {
    /// The concept's name.
    pub name: String,
    /// Where the segment holds it.
    pub place: BlockPlace,
}

/// The segment that holds a block's extra ids and where it holds the
/// qualifier and the value of each.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockIds {
    /// The segment id.
    pub segment: Vec<u8>,
    /// Where the segment holds the id qualifier.
    pub qualifier: BlockPlace,
    /// Where the segment holds the id value.
    pub value: BlockPlace,
}

/// An element of a segment, or one of its components.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlockPlace {
    /// 1-based element position.
    pub element: usize,
    /// 1-based component position inside the element, when the place names
    /// one.
    pub component: Option<usize>,
}

/// The name of a code and whether it names the patient.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeName {
    /// The name the code takes.
    pub name: String,
    /// Whether the code names the patient.
    pub patient: bool,
}

impl BlockDef {
    /// The form the block takes in `segment`; `None` when it takes none.
    pub fn form(&self, segment: &[u8]) -> Option<&BlockForm> {
        let at = (self.forms).binary_search_by(|form| form.segment.as_slice().cmp(segment));
        at.ok().map(|index| &self.forms[index])
    }
}

impl BlockForm {
    /// Where the segment holds `concept`; `None` when it holds none.
    pub fn place(&self, concept: &str) -> Option<BlockPlace> {
        let at = (self.concepts).binary_search_by(|held| held.name.as_str().cmp(concept));
        at.ok().map(|index| self.concepts[index].place)
    }
}
