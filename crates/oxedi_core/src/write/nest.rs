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
    /// By table: the rows each row of its parent table holds, by the
    /// parent's position; a table with no parent has one list, at 0.
    pub(super) children: Vec<Vec<Vec<usize>>>,
    /// By table anchored on a segment: its rows by `(anchor loop, position
    /// of the row whose instance holds them)`.
    pub(super) repeats: Vec<HashMap<(usize, usize), Vec<usize>>>,
    /// By table anchored on a segment, by row: the table whose reference
    /// placed the row.
    pub(super) placed_by: Vec<Vec<Option<usize>>>,
}

impl Nest {
    /// The rows of `table` that the row at `parent` (of its parent table)
    /// holds; every row for a table with no parent.
    pub(super) fn rows(&self, table: usize, parent: Option<usize>) -> &[usize] {
        self.children
            .get(table)
            .and_then(|lists| lists.get(parent.unwrap_or(0)))
            .map_or(&[], Vec::as_slice)
    }

    /// The rows of `table` that go in the instance of `anchor` opened by
    /// the row at `owner`.
    pub(super) fn repeat_rows(&self, table: usize, anchor: usize, owner: usize) -> &[usize] {
        self.repeats
            .get(table)
            .and_then(|map| map.get(&(anchor, owner)))
            .map_or(&[], Vec::as_slice)
    }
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
        let (mut children, mut repeats, mut placed_by) = Default::default();
        if def.segment.is_some() {
            let holders = segment_holders(tables.spec, plan, def);
            (repeats, placed_by) = nesting.segment_rows(index, rows, &holders);
        } else if let Some(parent) = def.parent {
            children = nesting.loop_rows(index, rows, parent);
        } else {
            children = vec![(0..rows.rows).collect()];
        }
        nest.children.push(children);
        nest.repeats.push(repeats);
        nest.placed_by.push(placed_by);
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

/// A table whose rows may hold the rows of another, and the loop of the
/// instance that holds them.
#[derive(Debug, Clone, Copy)]
struct Holder {
    anchor: LoopId,
    table: usize,
}

/// The tables whose rows hold the segments of `def`, a table anchored on a
/// segment, the deepest anchor first: a row with a reference to a row
/// anchored deeper goes in that row's instance.
fn segment_holders(spec: &Spec, plan: &WritePlan, def: &TableDef) -> Vec<Holder> {
    let holder = |&anchor: &LoopId| {
        let table = match plan.loops.get(anchor.index())?.instances {
            Instances::Rows { table } => table,
            // A declared table may anchor on two loops inside one row, which
            // its reference to the row does not tell apart.
            Instances::Inside { table } if def.kind == TableKind::Automatic => table,
            _ => return None,
        };
        Some(Holder { anchor, table })
    };
    let mut holders: Vec<Holder> = def.loops.iter().filter_map(holder).collect();
    holders.sort_by_key(|holder| Reverse(spec.ancestors(holder.anchor).len()));
    holders
}

/// The rows by `(anchor loop, position of the row that holds them)`, and by
/// row the table whose reference placed it.
type SegmentRows = (HashMap<(usize, usize), Vec<usize>>, Vec<Option<usize>>);

/// What placing a row reads and where it reports.
struct Nesting<'a, 't> {
    tables: WrittenTables<'a>,
    data: &'a [Data<'t>],
    /// By table: the position of each row by its row number.
    keys: Vec<HashMap<i64, usize>>,
    findings: &'a mut Vec<Finding>,
}

impl Nesting<'_, '_> {
    /// The rows of table `index`, anchored on a segment, by the instance
    /// that holds them.
    fn segment_rows(&mut self, index: usize, rows: &Data<'_>, holders: &[Holder]) -> SegmentRows {
        let mut held: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
        let mut placed_by = Vec::with_capacity(rows.rows);
        // The table a row with no reference at all is reported against.
        let last = holders.last().map_or(index, |holder| holder.table);
        for row in 0..rows.rows {
            let holder =
                (holders.iter()).find(|holder| rows.reference(holder.table, row).is_some());
            let at = self.place(index, row, holder.map_or(last, |holder| holder.table));
            let placed = holder.zip(at);
            if let Some((holder, at)) = placed {
                held.entry((holder.anchor.index(), at))
                    .or_default()
                    .push(row);
            }
            placed_by.push(placed.map(|(holder, _)| holder.table));
        }
        (held, placed_by)
    }

    /// The rows of table `index` that each row of `parent` holds.
    fn loop_rows(&mut self, index: usize, rows: &Data<'_>, parent: usize) -> Vec<Vec<usize>> {
        let parents = self.data.get(parent).map_or(0, |data| data.rows);
        let mut lists = vec![Vec::new(); parents];
        for row in 0..rows.rows {
            let list = (self.place(index, row, parent)).and_then(|at| lists.get_mut(at));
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
