//! The edges of a given `edges` table as a lineage: the parent of each
//! instance, found by its loop and ordinal.

use crate::spec::LoopId;

/// A loop instance: its loop, as the first copy of its name, and its 1-based
/// ordinal among the instances of that name, so one instance is one value
/// whichever parent its copy sits under.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Instance {
    pub(super) loop_id: LoopId,
    pub(super) ordinal: i64,
}

/// One edge that passed every check of its row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Link {
    pub(super) child: Instance,
    pub(super) parent: Instance,
    /// The edge's 0-based position in the given table.
    pub(super) row: usize,
}

/// The edges of a given `edges` table, sorted by child; no child has two.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Lineage {
    links: Vec<Link>,
}

impl Lineage {
    /// The lineage of `links`, sorted by child with no child twice.
    pub(super) fn new(links: Vec<Link>) -> Self {
        Lineage { links }
    }

    /// The parent of instance `ordinal` of the loop whose first copy is
    /// `loop_id`: the parent's loop (first copy), its ordinal and the
    /// 0-based row of the edge; `None` when no edge names that instance.
    #[cfg_attr(not(test), expect(dead_code))]
    pub(super) fn parent(&self, loop_id: LoopId, ordinal: i64) -> Option<(LoopId, i64, usize)> {
        let child = Instance { loop_id, ordinal };
        let at = (self.links)
            .binary_search_by_key(&child, |link| link.child)
            .ok()?;
        let link = self.links.get(at)?;
        Some((link.parent.loop_id, link.parent.ordinal, link.row))
    }
}
