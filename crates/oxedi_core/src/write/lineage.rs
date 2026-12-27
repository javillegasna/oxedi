//! The edges of a given `edges` table as a lineage: the parent of each
//! instance, found by its loop and ordinal, the chain of parents above it,
//! and the edges kept for the rows the tables hold.

use crate::spec::{LoopId, Spec};

use super::data::Data;
use super::finding::{EdgeFault, WriteError};
use super::written::WrittenTables;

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
    /// By loop index, where the links of that loop's instances start in
    /// `links`; one more entry ends the last loop's.
    starts: Vec<usize>,
    /// For each link, the index in `links` of its parent's own link, when
    /// the parent has one; found once, so a walk up the chain follows
    /// indices instead of searching at every step.
    up: Vec<Option<usize>>,
}

impl Lineage {
    /// The lineage of `links`, sorted by child with no child twice.
    pub(super) fn new(spec: &Spec, links: Vec<Link>) -> Self {
        let starts = (0..=spec.loops().len())
            .map(|loop_index| links.partition_point(|link| link.child.loop_id.index() < loop_index))
            .collect();
        let mut lineage = Lineage {
            links,
            starts,
            up: Vec::new(),
        };
        lineage.up = (lineage.links.iter())
            .map(|link| lineage.find(link.parent.loop_id, link.parent.ordinal))
            .collect();
        lineage
    }

    /// Keeps the edges whose child row the tables hold and leaves the others
    /// out, so a caller may write some rows of a reading with its edges
    /// whole. A loop no table holds has no rows to check: the edge of one of
    /// its instances is kept when a kept edge names that instance as its
    /// parent, so the chain from a row reaches the rows above it, and left
    /// out otherwise. A kept edge whose parent's loop anchors a table with
    /// no row of the parent's ordinal is refused, the first in row order.
    pub(super) fn given_rows(
        self,
        tables: WrittenTables<'_>,
        data: &[Data<'_>],
    ) -> Result<Lineage, WriteError> {
        let spec = tables.spec;
        let mut rows = Rows::new(tables, data);
        let mut keep = self.kept(&mut rows).into_iter();
        let links = (self.links.into_iter())
            .filter(|_| keep.next() == Some(true))
            .collect();
        let lineage = Lineage::new(spec, links);
        let missing = (lineage.links.iter())
            .filter_map(|link| match rows.find(link.parent)? {
                (table, false) => Some((*link, table)),
                (_, true) => None,
            })
            .min_by_key(|(link, _)| link.row);
        let Some((link, table)) = missing else {
            return Ok(lineage);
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

    /// Per link, whether it is kept: a child whose row a table holds keeps
    /// its edge; a child in a loop no table holds keeps it when a kept edge
    /// names the child as its parent. The second kind is decided from the
    /// first by a worklist that climbs each kept edge to its parent's edge
    /// once, so every link is visited at most once.
    fn kept(&self, rows: &mut Rows<'_, '_>) -> Vec<bool> {
        let held: Vec<Option<bool>> = (self.links.iter())
            .map(|link| rows.find(link.child).map(|(_, held)| held))
            .collect();
        let mut kept: Vec<bool> = held.iter().map(|held| *held == Some(true)).collect();
        let mut climb: Vec<usize> = (kept.iter().enumerate())
            .filter_map(|(at, &kept)| kept.then_some(at))
            .collect();
        while let Some(at) = climb.pop() {
            if let Some(&Some(above)) = self.up.get(at)
                && held.get(above) == Some(&None)
                && let Some(slot) = kept.get_mut(above)
                && !*slot
            {
                *slot = true;
                climb.push(above);
            }
        }
        kept
    }

    /// The index of the link of instance `ordinal` of the loop whose first
    /// copy is `loop_id`; `None` when no edge names that instance.
    pub(super) fn find(&self, loop_id: LoopId, ordinal: i64) -> Option<usize> {
        let child = Instance { loop_id, ordinal };
        let start = *self.starts.get(loop_id.index())?;
        let end = *self.starts.get(loop_id.index() + 1)?;
        let range = self.links.get(start..end)?;
        let at = position(range, ordinal, child, |link| link.child)?;
        Some(start + at)
    }

    /// The index of the link of the parent of link `at`'s child: the next
    /// step up the chain; `None` when no edge names that parent.
    pub(super) fn up_from(&self, at: usize) -> Option<usize> {
        self.up.get(at).copied().flatten()
    }

    /// The 0-based row, in the given table, of link `at`.
    pub(super) fn edge_row(&self, at: usize) -> Option<usize> {
        Some(self.links.get(at)?.row)
    }

    /// The parent link `at` names: its loop (first copy) and its ordinal.
    pub(super) fn parent_at(&self, at: usize) -> Option<(LoopId, i64)> {
        let parent = self.links.get(at)?.parent;
        Some((parent.loop_id, parent.ordinal))
    }

    /// The parent of instance `ordinal` of the loop whose first copy is
    /// `loop_id`: the parent's loop (first copy), its ordinal and the
    /// 0-based row of the edge; `None` when no edge names that instance.
    #[cfg_attr(not(test), expect(dead_code))]
    pub(super) fn parent(&self, loop_id: LoopId, ordinal: i64) -> Option<(LoopId, i64, usize)> {
        let link = self.links.get(self.find(loop_id, ordinal)?)?;
        Some((link.parent.loop_id, link.parent.ordinal, link.row))
    }
}

/// The `row` values of each table an edge names, sorted when an edge first
/// names the table, so each instance is found by binary search.
struct Rows<'d, 't> {
    tables: WrittenTables<'d>,
    data: &'d [Data<'t>],
    /// By table index, parallel to `data`.
    sorted: Vec<Option<Vec<i64>>>,
}

impl<'d, 't> Rows<'d, 't> {
    fn new(tables: WrittenTables<'d>, data: &'d [Data<'t>]) -> Self {
        let sorted = vec![None; data.len()];
        Rows {
            tables,
            data,
            sorted,
        }
    }

    /// The name of the table that holds the instances of `instance`'s loop
    /// and whether it has a row of `instance`; `None` when no table holds
    /// the loop.
    fn find(&mut self, instance: Instance) -> Option<(&'d str, bool)> {
        let table = self.tables.anchored(instance.loop_id)?;
        let data = self.data.get(table)?;
        let keys = self.sorted.get_mut(table)?.get_or_insert_with(|| {
            let mut keys: Vec<i64> = (0..data.rows).map(|row| data.key(row)).collect();
            keys.sort_unstable();
            keys
        });
        let held = position(keys, instance.ordinal, instance.ordinal, |&key| key).is_some();
        Some((data.name.as_str(), held))
    }
}

/// The index of `target` in `sorted`, whose items `key` orders by 1-based
/// ordinal first. A reading numbers instances 1, 2, … with no gap, so the
/// item is first looked for at `ordinal - 1`; rows left out leave gaps, and
/// then it is searched for.
fn position<T, K: Ord + Copy>(
    sorted: &[T],
    ordinal: i64,
    target: K,
    key: impl Fn(&T) -> K,
) -> Option<usize> {
    let direct = (ordinal.checked_sub(1))
        .and_then(|at| usize::try_from(at).ok())
        .filter(|&at| sorted.get(at).map(&key) == Some(target));
    direct.or_else(|| sorted.binary_search_by_key(&target, key).ok())
}
