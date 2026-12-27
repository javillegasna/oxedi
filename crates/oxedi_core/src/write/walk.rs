//! The loop instances the rows give inside an instance: one per row of the
//! table anchored on the loop, one per run of rows with equal values for a
//! loop the columns group, one around a row's columns of a loop below its
//! anchor (when they have a value or the loop is required), one around the
//! instances of the loops inside an implied loop, and one per envelope.

use crate::column::Cell;
use crate::spec::{LoopId, Usage};

use super::data::Data;
use super::emit::Emitter;
use super::nest::Holder;
use super::plan::{Instances, SegmentPlan, SegmentSource, ValueSource};

/// The rows an instance sits in.
#[derive(Debug, Clone)]
pub(super) struct Context {
    /// By table: the position of the row the instance sits in.
    pub(super) rows: Vec<Option<usize>>,
    /// Inside an instance given by a run of grouped rows: the table and the
    /// run, as a range of the rows its parent row holds.
    pub(super) run: Option<(usize, usize, usize)>,
}

impl Context {
    /// The position of the row of `table` the instance sits in.
    pub(super) fn row(&self, table: usize) -> Option<usize> {
        self.rows.get(table).copied().flatten()
    }

    /// The context inside the instance that row `row` of `table` gives.
    fn at(&self, table: usize, row: usize, run: Option<(usize, usize, usize)>) -> Context {
        let mut rows = self.rows.clone();
        if let Some(slot) = rows.get_mut(table) {
            *slot = Some(row);
        }
        Context { rows, run }
    }
}

/// Whether a column of `segment` has a value in row `row` of `data`, its
/// table's.
pub(super) fn has_value(segment: &SegmentPlan, data: &Data<'_>, row: usize) -> bool {
    segment.elements.iter().any(|element| match element.value {
        ValueSource::Column { column } => match data.cell(column, row) {
            Cell::Null => false,
            Cell::List(list) => !list.is_empty(),
            _ => true,
        },
        _ => false,
    })
}

impl Emitter<'_> {
    pub(super) fn loop_instances(&self, id: LoopId) -> Option<Instances> {
        self.plan.loops.get(id.index()).map(|plan| plan.instances)
    }

    /// The rows of `table` that give instances of loop `id` in the context:
    /// those of the row that holds them, cut to the context's run when the
    /// run is of that table.
    fn rows_in(&self, id: LoopId, table: usize, context: &Context) -> &[usize] {
        let holder = Holder::above(self.spec, self.plan, id)
            .and_then(|holder| Some((holder, context.row(holder.table)?)));
        let rows = self.nest.rows(table, holder);
        match context.run {
            Some((run_table, from, to)) if run_table == table => rows.get(from..to).unwrap_or(&[]),
            _ => rows,
        }
    }

    /// The instances of loop `id` inside an instance with `context`.
    pub(super) fn instances(&self, id: LoopId, context: &Context) -> Vec<Context> {
        let one = |written: bool| written.then(|| context.clone()).into_iter().collect();
        match self.loop_instances(id) {
            None | Some(Instances::Absent) => Vec::new(),
            Some(Instances::Envelope) => one(true),
            Some(Instances::Rows { table }) => (self.rows_in(id, table, context).iter())
                .map(|&row| context.at(table, row, None))
                .collect(),
            Some(Instances::Groups { table }) => self.groups(id, table, context),
            Some(Instances::Inside { table }) => one(self.is_inside(id, table, context)),
            Some(Instances::Implied) => {
                one((self.spec.get(id).children.iter())
                    .any(|&child| self.has_instance(child, context)))
            }
        }
    }

    /// Whether loop `id` has an instance inside an instance with `context`.
    pub(super) fn has_instance(&self, id: LoopId, context: &Context) -> bool {
        match self.loop_instances(id) {
            Some(Instances::Rows { table }) => !self.rows_in(id, table, context).is_empty(),
            _ => !self.instances(id, context).is_empty(),
        }
    }

    /// Whether the row of `table` in the context gives an instance of loop
    /// `id`, flattened into it: the loop is required or the row has data.
    fn is_inside(&self, id: LoopId, table: usize, context: &Context) -> bool {
        context.row(table).is_some_and(|row| {
            self.spec.get(id).usage == Usage::Required || self.has_data(id, table, row)
        })
    }

    /// One instance per run of consecutive rows of `table` whose columns
    /// reading loop `id` hold the same values.
    fn groups(&self, id: LoopId, table: usize, context: &Context) -> Vec<Context> {
        let rows = self.rows_in(id, table, context);
        let offset = match context.run {
            Some((run_table, from, _)) if run_table == table => from,
            _ => 0,
        };
        let columns = self
            .layout
            .group_columns
            .get(id.index())
            .map_or(&[][..], Vec::as_slice);
        let Some(data) = self.data.get(table) else {
            return Vec::new();
        };
        let same = |a: usize, b: usize| {
            columns
                .iter()
                .all(|&column| data.cell(column, a) == data.cell(column, b))
        };
        let mut instances = Vec::new();
        let mut from = 0;
        while let Some(&first) = rows.get(from) {
            let to = rows
                .iter()
                .skip(from)
                .position(|&row| !same(first, row))
                .map_or(rows.len(), |at| from + at);
            let run = (table, offset + from, offset + to);
            instances.push(context.at(table, first, Some(run)));
            from = to;
        }
        instances
    }

    /// Whether a column of `table` writes a value, or a table anchored on a
    /// segment a row, in loop `id` or in a loop inside it that the same row
    /// gives, for `row`.
    fn has_data(&self, id: LoopId, table: usize, row: usize) -> bool {
        let Some(data) = self.data.get(table) else {
            return false;
        };
        let written = |segment: &SegmentPlan| match segment.source {
            SegmentSource::Row { table: other, .. } => {
                other == table && has_value(segment, data, row)
            }
            SegmentSource::Repeat { table: other } => {
                let holder = Holder::new(self.spec, id, table);
                !self.nest.rows(other, Some((holder, row))).is_empty()
            }
            SegmentSource::Envelope => false,
        };
        let own =
            (self.plan.loops.get(id.index())).is_some_and(|plan| plan.segments.iter().any(written));
        own || self.spec.get(id).children.iter().any(|&child| {
            self.loop_instances(child) == Some(Instances::Inside { table })
                && self.has_data(child, table, row)
        })
    }
}
