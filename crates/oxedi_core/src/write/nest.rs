//! The rows of each table nested under the rows above them, by their
//! reference columns: which rows a parent row holds, in row order, and in
//! which loop instance each row of a table anchored on a segment goes.

use std::cmp::Reverse;
use std::collections::HashMap;
use std::collections::hash_map::Entry;

use crate::spec::{LoopId, Spec, TableDef, TableKind};

use super::data::Data;
use super::finding::Finding;
use super::plan::{Instances, WritePlan};
use super::written::WrittenTables;

/// Where every row goes.
#[derive(Debug, Clone, Default)]
pub(super) struct Nest {
    /// By table: its rows by the instance that holds them.
    placed: Vec<Placed>,
    /// By table: what may hold its rows, the nearest first.
    holders: Vec<Vec<Holder>>,
}

/// The rows of one table, by the instance that holds them.
#[derive(Debug, Clone)]
enum Placed {
    /// Every row, in no instance.
    Top(Vec<usize>),
    /// By holder, in the order of the table's holders: the rows each of the
    /// holding table's rows holds, by its position.
    Under(Vec<Vec<Vec<usize>>>),
}

/// A table whose rows hold the rows of another, in the instance of `anchor`,
/// the first copy of a loop, that each gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Holder {
    anchor: LoopId,
    pub(super) table: usize,
}

impl Holder {
    /// The holder that gives the instances of `anchor` from `table`.
    pub(super) fn new(spec: &Spec, anchor: LoopId, table: usize) -> Self {
        let anchor = spec.first_copy(anchor);
        Holder { anchor, table }
    }

    /// What holds the instances of loop `id`: the nearest loop above it with
    /// one instance per row of a table; `None` when no loop above has.
    pub(super) fn above(spec: &Spec, plan: &WritePlan, id: LoopId) -> Option<Self> {
        let up = |&at: &LoopId| spec.get(at).parent;
        std::iter::successors(up(&id), up).find_map(|above| {
            match plan.loops.get(above.index())?.instances {
                Instances::Rows { table } => Some(Holder::new(spec, above, table)),
                _ => None,
            }
        })
    }

    /// What holds the segments a table of kind `kind` gives in loop `id`: the
    /// table whose row gives the instance.
    fn of_segment(spec: &Spec, plan: &WritePlan, kind: TableKind, id: LoopId) -> Option<Self> {
        match plan.loops.get(id.index())?.instances {
            Instances::Rows { table } => Some(Holder::new(spec, id, table)),
            // A declared table may anchor on two loops inside one row, which
            // its reference to the row does not tell apart.
            Instances::Inside { table } if kind == TableKind::Automatic => {
                Some(Holder::new(spec, id, table))
            }
            _ => None,
        }
    }

    /// Everything that may hold a row of `def`, the deepest first: a row goes
    /// under the first it has a reference to.
    fn all(spec: &Spec, plan: &WritePlan, def: &TableDef) -> Vec<Self> {
        let mut found: Vec<(usize, Holder)> = (def.loops.iter())
            .filter_map(|&id| {
                let holder = match def.segment {
                    Some(_) => Holder::of_segment(spec, plan, def.kind, id),
                    None => Holder::above(spec, plan, id),
                };
                Some((spec.ancestors(id).len(), holder?))
            })
            .collect();
        found.sort_by_key(|(depth, _)| Reverse(*depth));
        let mut holders: Vec<Holder> = Vec::with_capacity(found.len());
        for (_, holder) in found {
            if !holders.contains(&holder) {
                holders.push(holder);
            }
        }
        holders
    }
}

impl Nest {
    /// The rows of `table` in the instance of `holder` its row `row` gives;
    /// every row for a table nothing holds.
    pub(super) fn rows(&self, table: usize, holder: Option<(Holder, usize)>) -> &[usize] {
        let rows = match (self.placed.get(table), holder) {
            (Some(Placed::Top(rows)), _) => Some(rows),
            (Some(Placed::Under(lists)), Some((holder, row))) => (self.holders.get(table))
                .and_then(|holders| holders.iter().position(|other| *other == holder))
                .and_then(|at| lists.get(at)?.get(row)),
            _ => None,
        };
        rows.map_or(&[], Vec::as_slice)
    }

    /// The table whose reference places row `row` of `rows`, the data of
    /// `table`.
    pub(super) fn placed_by(&self, table: usize, rows: &Data<'_>, row: usize) -> Option<usize> {
        nearest(self.holders.get(table)?, rows, row).map(|(_, holder)| holder.table)
    }
}

/// The first of `holders` that row `row` has a reference to, with its
/// position among them.
fn nearest(holders: &[Holder], rows: &Data<'_>, row: usize) -> Option<(usize, Holder)> {
    (holders.iter().copied().enumerate())
        .find(|(_, holder)| rows.reference(holder.table, row).is_some())
}

/// Nests every row, and reports the rows that cannot be placed and the row
/// numbers two rows of a table that others refer to share.
pub(super) fn nest(
    tables: WrittenTables<'_>,
    plan: &WritePlan,
    data: &[Data<'_>],
    findings: &mut Vec<Finding>,
) -> Nest {
    let keys = (data.iter().enumerate())
        .map(|(index, table)| row_keys(tables, index, table, findings))
        .collect();
    let mut nesting = Nesting {
        tables,
        data,
        keys,
        findings,
    };
    let mut nest = Nest::default();
    for (index, (def, rows)) in tables.all().iter().zip(data).enumerate() {
        let holders = Holder::all(tables.spec, plan, def);
        nest.placed
            .push(if def.segment.is_none() && holders.is_empty() {
                Placed::Top((0..rows.rows).collect())
            } else {
                Placed::Under(nesting.rows_under(index, rows, &holders))
            });
        nest.holders.push(holders);
    }
    nest
}

/// The position of each row of table `index` by its row number, which the
/// tables below refer to it by; empty when none does. A number carried twice
/// is a finding and names its first row.
fn row_keys(
    tables: WrittenTables<'_>,
    index: usize,
    table: &Data<'_>,
    findings: &mut Vec<Finding>,
) -> HashMap<i64, usize> {
    let referred = (tables.all().iter()).any(|def| def.ancestors.contains(&index));
    if !referred {
        return HashMap::new();
    }
    let mut keys = HashMap::with_capacity(table.rows);
    for row in 0..table.rows {
        let value = table.key(row);
        match keys.entry(value) {
            Entry::Vacant(free) => {
                free.insert(row);
            }
            Entry::Occupied(first) => findings.push(Finding::DuplicateRowNumber {
                table: table.name.clone(),
                row,
                value,
                first: *first.get(),
            }),
        }
    }
    keys
}

/// What placing a row reads and where it reports.
struct Nesting<'a, 't> {
    tables: WrittenTables<'a>,
    data: &'a [Data<'t>],
    /// By table: the position of each row by its row number.
    keys: Vec<HashMap<i64, usize>>,
    findings: &'a mut Vec<Finding>,
}

impl Nesting<'_, '_> {
    /// The rows of table `index` by holder and by the holder's row; a row
    /// with no reference to any is reported against the outermost.
    fn rows_under(
        &mut self,
        index: usize,
        rows: &Data<'_>,
        holders: &[Holder],
    ) -> Vec<Vec<Vec<usize>>> {
        let held = |holder: &Holder| self.data.get(holder.table).map_or(0, |data| data.rows);
        let mut lists: Vec<_> = (holders.iter())
            .map(|holder| vec![Vec::new(); held(holder)])
            .collect();
        let last = holders.last().map_or(index, |holder| holder.table);
        for row in 0..rows.rows {
            let holder = nearest(holders, rows, row);
            let at = self.place(index, row, holder.map_or(last, |(_, holder)| holder.table));
            let list = holder
                .zip(at)
                .and_then(|((holder, _), at)| lists.get_mut(holder)?.get_mut(at));
            if let Some(list) = list {
                list.push(row);
            }
        }
        lists
    }

    /// The position of the row of `owner` that row `row` of table `index`
    /// refers to, once its other references are checked against it; `None`,
    /// reported, when it refers to none.
    fn place(&mut self, index: usize, row: usize, owner: usize) -> Option<usize> {
        let rows = self.data.get(index)?;
        let value = rows.reference(owner, row);
        let at = value.and_then(|value| self.keys.get(owner)?.get(&value).copied());
        match at {
            Some(at) => self.contradictions(index, row, owner, at),
            None => self.findings.push(Finding::MissingParent {
                table: rows.name.clone(),
                row,
                column: self.tables.reference(owner),
                value,
                parent: self.tables.name(owner),
            }),
        }
        at
    }

    /// Reports each reference of row `row` of `table` to a table above
    /// `owner` that differs from the reference of the row it belongs to,
    /// `owner_row` of `owner`.
    fn contradictions(&mut self, table: usize, row: usize, owner: usize, owner_row: usize) {
        let (Some(rows), Some(owners), Some(def)) = (
            self.data.get(table),
            self.data.get(owner),
            self.tables.get(owner),
        ) else {
            return;
        };
        for &ancestor in &def.ancestors {
            let (Some(value), Some(expected)) = (
                rows.reference(ancestor, row),
                owners.reference(ancestor, owner_row),
            ) else {
                continue;
            };
            if value == expected {
                continue;
            }
            self.findings.push(Finding::MismatchedReference {
                table: rows.name.clone(),
                row,
                column: self.tables.reference(ancestor),
                value,
                through: self.tables.reference(owner),
                parent: owners.name.clone(),
                parent_row: owner_row,
                expected,
            });
        }
    }
}
