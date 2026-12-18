//! A compiled block: the segments that carry one idea and where each concept
//! sits in each.

/// A block as the spec compiled it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockDef {
    /// The block's name, the key it has under `blocks`.
    pub name: String,
    /// The segments the block takes, sorted by segment id.
    pub forms: Vec<BlockForm>,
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

/// An element of a segment, or one of its components.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlockPlace {
    /// 1-based element position.
    pub element: usize,
    /// 1-based component position inside the element, when the place names
    /// one.
    pub component: Option<usize>,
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
