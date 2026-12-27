//! A given `edges` table checked against the rows' reference columns: the
//! chain of edges above each row of a loop table, a reference column that
//! names another instance refused, and an empty one filled from the chain.

use crate::column::Tables;
use crate::spec::{LoopId, TableDef};

use super::data::Data;
use super::edges::read_edges;
use super::finding::{EdgeFault, WriteError};
use super::lineage::Lineage;
use super::written::WrittenTables;

/// The `edges` table of `tables`, read, kept for the rows `data` holds,
/// checked against their reference columns and used to fill the empty ones;
/// `None` when it is not given.
pub(super) fn checked_edges(
    written: WrittenTables<'_>,
    tables: &Tables,
    data: &mut [Data<'_>],
) -> Result<Option<Lineage>, WriteError> {
    let Some(lineage) = read_edges(written.spec, tables)? else {
        return Ok(None);
    };
    let lineage = lineage.given_rows(written, data)?;
    settle(written, &lineage, data)?;
    Ok(Some(lineage))
}

/// Checks the rows of the loop tables against the edges and fills their
/// empty reference columns. From a row's instance the chain of edges is
/// followed up; where it reaches an instance of an ancestor table's anchor
/// loop, a reference column to that table holding another ordinal refuses
/// the row's own edge, the first in row order, and an empty one takes the
/// instance's ordinal. A chain that passes by a table the row refers to, a
/// patient when the edges put a claim under its subscriber, refuses it too.
/// A row whose instance has no edge, or a chain that stops before an
/// ancestor, decides nothing for it: the reference column places the row,
/// and an empty one stays a missing parent.
fn settle(
    tables: WrittenTables<'_>,
    lineage: &Lineage,
    data: &mut [Data<'_>],
) -> Result<(), WriteError> {
    let mut first: Option<(usize, EdgeFault)> = None;
    for (index, def) in tables.iter() {
        let climb = data
            .get(index)
            .and_then(|rows| Climb::new(tables, lineage, def, rows));
        let Some(climb) = climb else {
            continue;
        };
        let mut derived = Vec::new();
        let fault = (0..climb.rows.rows)
            .filter_map(|row| climb.walk(row, &mut derived))
            .min_by_key(|(edge, _)| *edge);
        first = first.into_iter().chain(fault).min_by_key(|(edge, _)| *edge);
        if let Some(rows) = data.get_mut(index) {
            rows.derived = derived;
        }
    }
    match first {
        None => Ok(()),
        Some((row, fault)) => Err(WriteError::Edge { row, fault }),
    }
}

/// The walk up the edges from the rows of one loop table.
#[derive(Clone, Copy)]
struct Climb<'a, 't> {
    tables: WrittenTables<'a>,
    lineage: &'a Lineage,
    rows: &'a Data<'t>,
    /// The loop, as its first copy, whose instances give the rows.
    loop_id: LoopId,
}

impl<'a, 't> Climb<'a, 't> {
    /// The walk of a table with ancestors whose rows are the
    /// instances of one loop name; `None` for a table anchored on a segment
    /// (its rows are no instances), on loops of several names, or with no
    /// table above.
    fn new(
        tables: WrittenTables<'a>,
        lineage: &'a Lineage,
        def: &TableDef,
        rows: &'a Data<'t>,
    ) -> Option<Self> {
        if def.ancestors.is_empty() || def.segment.is_some() {
            return None;
        }
        let (first, others) = def.loops.split_first()?;
        let loop_id = tables.spec.first_copy(*first);
        let climb = Climb {
            tables,
            lineage,
            rows,
            loop_id,
        };
        (others.iter())
            .all(|&other| tables.spec.first_copy(other) == loop_id)
            .then_some(climb)
    }

    /// Walks the chain of edges above `row`'s instance: an ancestor whose
    /// reference cell is empty gets the ordinal of the instance reached in
    /// `derived`, and the first whose cell names another ordinal is the
    /// fault of the row's own edge, returned with that edge's 0-based row.
    fn walk(&self, row: usize, derived: &mut Derived) -> Option<(usize, EdgeFault)> {
        let at = self.lineage.find(self.loop_id, self.rows.key(row))?;
        let mut nearer = self.rows.refs.len();
        for (position, above, edges) in self.reached(at) {
            let skipped = position + 1..nearer;
            nearer = position;
            let given = self.rows.given_reference(above, row);
            let fault = self.passed_by(at, row, skipped).or_else(|| {
                let value = given.filter(|&value| value != edges)?;
                self.contradicts(at, row, above, value, edges)
            });
            if fault.is_some() {
                return fault;
            }
            if given.is_none() {
                derive(derived, above, row, self.rows.rows, edges);
            }
        }
        None
    }

    /// The fault of link `at`, the own edge of `row`, when the row refers to
    /// a table the chain passes by: one of `skipped`, a range of its
    /// references, which are the outermost first.
    fn passed_by(
        &self,
        at: usize,
        row: usize,
        skipped: std::ops::Range<usize>,
    ) -> Option<(usize, EdgeFault)> {
        let (above, value) = (self.rows.refs.get(skipped)?.iter())
            .find_map(|&(above, _)| Some((above, self.rows.given_reference(above, row)?)))?;
        let fault = EdgeFault::PassedBy {
            table: self.rows.name.clone(),
            table_row: row,
            column: self.tables.reference(above),
            value,
        };
        Some((self.lineage.edge_row(at)?, fault))
    }

    /// The fault of link `at`, the own edge of `row`, whose reference
    /// `value` to table `above` is not the ordinal `edges` reached.
    fn contradicts(
        &self,
        at: usize,
        row: usize,
        above: usize,
        value: i64,
        edges: i64,
    ) -> Option<(usize, EdgeFault)> {
        let own = self.lineage.edge_row(at)?;
        let column = self.tables.reference(above);
        let fault = EdgeFault::Contradicts {
            table: self.rows.name.clone(),
            table_row: row,
            column,
            value,
            edges,
        };
        Some((own, fault))
    }

    /// The ancestor tables of the rows that the chain above link `at`
    /// reaches, nearest first, each with its position among the references
    /// and the ordinal of the instance reached.
    /// The walk ends at the last ancestor and takes at most as many steps as
    /// the spec has loops, so a chain the given edges close into a cycle
    /// ends too.
    fn reached(&self, at: usize) -> impl Iterator<Item = (usize, usize, i64)> + '_ {
        let lineage = self.lineage;
        let position = |table| (self.rows.refs.iter()).position(|&(above, _)| above == table);
        std::iter::successors(Some(at), move |&at| lineage.up_from(at))
            .take(self.tables.spec.loops().len())
            .filter_map(move |at| lineage.parent_at(at))
            .filter_map(move |(loop_id, ordinal)| {
                let table = self.tables.anchored(loop_id)?;
                Some((position(table)?, table, ordinal))
            })
            .take(self.rows.refs.len())
    }
}

/// The references derived for one table, as [`Data::derived`] holds them.
type Derived = Vec<(usize, Vec<Option<i64>>)>;

/// Records `value` as row `row`'s reference to table `above`, giving that
/// table its vector of `rows` cells when this is its first value. A table
/// has a handful of tables above it, so the search is over that handful.
fn derive(derived: &mut Derived, above: usize, row: usize, rows: usize, value: i64) {
    let at = match derived.iter().position(|(table, _)| *table == above) {
        Some(at) => at,
        None => {
            derived.push((above, vec![None; rows]));
            derived.len() - 1
        }
    };
    let slot = derived
        .get_mut(at)
        .and_then(|(_, values)| values.get_mut(row));
    if let Some(slot) = slot {
        *slot = Some(value);
    }
}
