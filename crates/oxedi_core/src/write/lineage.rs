//! The edges of a given `edges` table as a lineage: the parent of each
//! instance, found by its loop and ordinal, and the edges kept for the rows
//! the tables hold.

use crate::spec::{LoopId, Spec};

use super::data::Data;
use super::finding::{EdgeFault, WriteError};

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

    /// Keeps the edges whose child row the tables hold and leaves the others
    /// out, so a caller may write some rows of a reading with its edges
    /// whole. A kept edge whose parent's loop anchors a table with no row of
    /// the parent's ordinal is refused, the first in row order. A loop no
    /// table holds has no rows: an edge from it is left out, an edge to it
    /// is kept.
    pub(super) fn given_rows(
        mut self,
        spec: &Spec,
        data: &[Data<'_>],
    ) -> Result<Lineage, WriteError> {
        let mut rows = Rows::new(data);
        (self.links).retain(|link| matches!(rows.find(spec, link.child), Some((_, true))));
        let missing = (self.links.iter())
            .filter_map(|link| match rows.find(spec, link.parent)? {
                (table, false) => Some((*link, table)),
                (_, true) => None,
            })
            .min_by_key(|(link, _)| link.row);
        let Some((link, table)) = missing else {
            return Ok(self);
        };
        Err(WriteError::Edge {
            row: link.row,
            fault: EdgeFault::NoSuchRow {
                loop_name: spec.loop_name(link.parent.loop_id).to_owned(),
                ordinal: link.parent.ordinal,
                table: table.to_owned(),
            },
        })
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

/// The `row` values of each table an edge names, sorted when an edge first
/// names the table, so each instance is found by binary search.
struct Rows<'d, 't> {
    data: &'d [Data<'t>],
    /// By table index, parallel to `data`.
    sorted: Vec<Option<Vec<i64>>>,
}

impl<'d, 't> Rows<'d, 't> {
    fn new(data: &'d [Data<'t>]) -> Self {
        let sorted = vec![None; data.len()];
        Rows { data, sorted }
    }

    /// The name of the table that holds the instances of `instance`'s loop
    /// and whether it has a row of `instance`; `None` when no table holds
    /// the loop.
    fn find(&mut self, spec: &Spec, instance: Instance) -> Option<(&'d str, bool)> {
        let table = spec.reads().anchored(instance.loop_id)?;
        let data = self.data.get(table)?;
        let keys = self.sorted.get_mut(table)?.get_or_insert_with(|| {
            let mut keys: Vec<i64> = (0..data.rows).map(|row| data.key(row)).collect();
            keys.sort_unstable();
            keys
        });
        let held = keys.binary_search(&instance.ordinal).is_ok();
        Some((data.name.as_str(), held))
    }
}
