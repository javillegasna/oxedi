//! A given `edges` table checked against the rows' reference columns: the
//! chain of edges above each row of a loop table, and a reference column
//! that names another instance refused.

use crate::column::Tables;
use crate::spec::{LoopId, Spec, TableDef, TableKind};

use super::data::Data;
use super::edges::read_edges;
use super::finding::{EdgeFault, WriteError};
use super::lineage::Lineage;

/// The `edges` table of `tables`, read, kept for the rows `data` holds and
/// checked against their reference columns; `None` when it is not given.
pub(super) fn checked_edges(
    spec: &Spec,
    tables: &Tables,
    data: &[Data<'_>],
) -> Result<Option<Lineage>, WriteError> {
    let Some(lineage) = read_edges(spec, tables)? else {
        return Ok(None);
    };
    let lineage = lineage.given_rows(spec, data)?;
    settle(spec, &lineage, data)?;
    Ok(Some(lineage))
}

/// Checks the rows of the loop tables against the edges. From a row's
/// instance the chain of edges is followed up; where it reaches an instance
/// of an ancestor table's anchor loop and the row's reference column to
/// that table holds another ordinal, the row's own edge is refused, the
/// first in row order. A row whose instance has no edge, or a chain that
/// stops before an ancestor, decides nothing: the reference column places
/// the row.
fn settle(spec: &Spec, lineage: &Lineage, data: &[Data<'_>]) -> Result<(), WriteError> {
    let first = (spec.tables().iter().zip(data))
        .filter_map(|(def, rows)| Climb::new(spec, lineage, def, rows))
        .flat_map(|climb| (0..climb.rows.rows).filter_map(move |row| climb.contradiction(row)))
        .min_by_key(|(edge, _)| *edge);
    match first {
        None => Ok(()),
        Some((row, fault)) => Err(WriteError::Edge { row, fault }),
    }
}

/// The walk up the edges from the rows of one loop table.
#[derive(Clone, Copy)]
struct Climb<'a, 't> {
    spec: &'a Spec,
    lineage: &'a Lineage,
    rows: &'a Data<'t>,
    /// The loop, as its first copy, whose instances give the rows.
    loop_id: LoopId,
}

impl<'a, 't> Climb<'a, 't> {
    /// The walk of a declared table with ancestors whose rows are the
    /// instances of one loop name; `None` for a table anchored on a segment
    /// (its rows are no instances), on loops of several names, or with no
    /// table above.
    fn new(
        spec: &'a Spec,
        lineage: &'a Lineage,
        def: &TableDef,
        rows: &'a Data<'t>,
    ) -> Option<Self> {
        if def.ancestors.is_empty() || def.kind != TableKind::Declared || def.segment.is_some() {
            return None;
        }
        let (first, others) = def.loops.split_first()?;
        let loop_id = spec.first_copy(*first);
        let climb = Climb {
            spec,
            lineage,
            rows,
            loop_id,
        };
        (others.iter())
            .all(|&other| spec.first_copy(other) == loop_id)
            .then_some(climb)
    }

    /// The fault of `row`'s own edge when the chain of edges above its
    /// instance reaches an ancestor's instance its reference column does not
    /// name, with that edge's 0-based row.
    fn contradiction(&self, row: usize) -> Option<(usize, EdgeFault)> {
        let at = self.lineage.find(self.loop_id, self.rows.key(row))?;
        let own = self.lineage.edge_row(at)?;
        let (above, value, edges) = self.reached(at).find_map(|(above, edges)| {
            let value = self.rows.reference(above, row)?;
            (value != edges).then_some((above, value, edges))
        })?;
        let column = self.spec.tables().get(above)?.reference.clone();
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
    /// reaches, nearest first, each with the ordinal of the instance reached.
    /// The walk ends at the last ancestor and takes at most as many steps as
    /// the spec has loops, so a chain the given edges close into a cycle
    /// ends too.
    fn reached(&self, at: usize) -> impl Iterator<Item = (usize, i64)> + '_ {
        let lineage = self.lineage;
        let ancestor = |table: &usize| self.rows.refs.iter().any(|(above, _)| above == table);
        std::iter::successors(Some(at), move |&at| lineage.up_from(at))
            .take(self.spec.loops().len())
            .filter_map(move |at| lineage.parent_at(at))
            .filter_map(move |(loop_id, ordinal)| {
                let table = self.spec.reads().anchored(loop_id)?;
                ancestor(&table).then_some((table, ordinal))
            })
            .take(self.rows.refs.len())
    }
}
