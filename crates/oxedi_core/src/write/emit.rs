//! The walk that writes the file: every loop instance the rows give, its
//! segments and child loops in position order, and the envelope's counts
//! and control numbers.
//!
//! An instance's context holds the row of each table it sits in, and, inside
//! an instance given by a run of grouped rows, the run. A segment a row
//! writes is written when one of its columns has a value, or when it opens
//! the instance. The rows of a table anchored on a segment are cut
//! into segments where the values outside their groups (or their segment
//! index) change, or when a segment holds as many groups as it can.

use crate::column::Cell;
use crate::spec::{ControlCount, EnvelopeField, LoopId, Spec};
use crate::value::{date_display, time_display};

use super::data::Data;
use super::envelope::{Envelope, EnvelopeValue, Field, control_text, trigger_rule, trigger_values};
use super::finding::{Finding, ValueOrigin};
use super::layout::{Item, Layout};
use super::nest::Nest;
use super::plan::{Instances, SegmentPlan, SegmentSource, ValueSource, WritePlan};
use super::render::Part;
use super::trace::{Src, Traces};
use super::walk::Context;
use super::written::WrittenTables;
use crate::delimiters::{DelimiterRole, Syntax};
use crate::message::ElementRef;

/// The writer's state while it walks the loops.
pub(super) struct Emitter<'a> {
    pub(super) spec: &'a Spec,
    pub(super) tables: WrittenTables<'a>,
    pub(super) plan: &'a WritePlan,
    pub(super) layout: &'a Layout,
    pub(super) data: &'a [Data<'a>],
    pub(super) nest: &'a Nest,
    pub(super) envelope: &'a Envelope,
    /// The bytes every segment is written with, except the interchange header,
    /// which is written without a release byte.
    pub(super) syntax: Syntax,
    /// Every delimiter byte the file uses, with its role.
    pub(super) delimiters: Vec<(u8, DelimiterRole)>,
    pub(super) out: Vec<u8>,
    pub(super) traces: Traces,
    pub(super) findings: Vec<Finding>,
    /// By table: the last row written.
    pub(super) last: Vec<Option<usize>>,
    /// By loop: the next control number.
    pub(super) counters: Vec<u64>,
    pub(super) parts: Vec<Part>,
    pub(super) texts: Vec<u8>,
}

impl Emitter<'_> {
    /// Writes every instance of the spec's top-level loops.
    pub(super) fn run(&mut self) {
        let context = Context {
            rows: vec![None; self.tables.all().len()],
            run: None,
        };
        for &root in self.spec.roots() {
            self.write_loop(root, &context);
        }
    }

    /// Writes the instances of loop `id` inside an instance with `context`
    /// and returns how many they are.
    fn write_loop(&mut self, id: LoopId, context: &Context) -> usize {
        let instances = self.instances(id, context);
        for inner in &instances {
            self.instance(id, inner);
        }
        instances.len()
    }

    fn instance(&mut self, id: LoopId, context: &Context) {
        if let Some(Instances::Rows { table }) = self.loop_instances(id)
            && let Some(row) = context.row(table)
        {
            self.enter(table, row);
        }
        let start = self.traces.len();
        let mut children = 0;
        let mut control = None;
        let layout = self.layout;
        let order = layout.order.get(id.index()).map_or(&[][..], Vec::as_slice);
        for &item in order {
            match item {
                Item::Segment(at) => control = self.segment(id, at, context).or(control),
                Item::Loop(child) => children += self.write_loop(child, context),
            }
        }
        self.close(id, start, children, control.unwrap_or_default());
    }

    /// Writes what plan segment `at` of loop `id` gives in this instance;
    /// the trigger of an envelope loop returns its control number.
    fn segment(&mut self, id: LoopId, at: usize, context: &Context) -> Option<Vec<u8>> {
        let plan = self.plan;
        let segment = plan.loops.get(id.index())?.segments.get(at)?;
        match segment.source {
            SegmentSource::Envelope => return Some(self.envelope_trigger(id)),
            SegmentSource::Row { table, .. } => self.row_segment(id, at, segment, table, context),
            SegmentSource::Repeat { table } => self.repeat_segments(id, segment, table, context),
        }
        None
    }

    /// Writes the end of an envelope loop: what it counts since trace `start`
    /// or among its `children`, and its trigger's control number.
    fn close(&mut self, id: LoopId, start: usize, children: usize, control: Vec<u8>) {
        let def = self.spec.get(id);
        let (Some(end), Some(rule)) = (&def.end, def.control) else {
            return;
        };
        let count = match rule.count {
            ControlCount::Segments => self.traces.len() - start + 1,
            ControlCount::Children => children,
        };
        self.parts.clear();
        self.texts.clear();
        let mut values = [
            (rule.count_element, count.to_string().into_bytes()),
            (rule.closer_element, control),
        ];
        values.sort_by_key(|(element, _)| *element);
        for (element, text) in values {
            if element == rule.closer_element {
                self.traces
                    .entry(element, None, Src::Field(Field::ControlNumber));
            }
            self.push_text(element, None, &text);
        }
        self.finish_segment(end, None);
    }

    /// Marks a row of `table` as written, and reports it when the table
    /// lists it before a row already written.
    pub(super) fn enter(&mut self, table: usize, row: usize) {
        let Some(slot) = self.last.get_mut(table) else {
            return;
        };
        let previous = *slot;
        *slot = Some(previous.map_or(row, |previous| previous.max(row)));
        let Some(previous) = previous.filter(|&previous| row < previous) else {
            return;
        };
        let def = self.tables.get(table);
        let above = match def.and_then(|def| def.segment.as_ref()) {
            Some(_) => self
                .nest
                .placed_by
                .get(table)
                .and_then(|rows| rows.get(row).copied().flatten()),
            None => def.and_then(|def| def.parent),
        };
        let (Some(above), Some(data)) = (above, self.data.get(table)) else {
            return;
        };
        self.findings.push(Finding::OutOfOrder {
            table: data.name.clone(),
            row,
            column: self.tables.reference(above),
            value: data.reference(above, row).unwrap_or_default(),
            previous,
        });
    }

    /// Writes the trigger of an envelope loop and returns its control number.
    fn envelope_trigger(&mut self, id: LoopId) -> Vec<u8> {
        let def = self.spec.get(id);
        let Some(rule) = def.control else {
            return Vec::new();
        };
        let trigger = def.trigger.segment.clone();
        let number = self
            .counters
            .get(id.index())
            .copied()
            .unwrap_or(self.envelope.control_number);
        if let Some(counter) = self.counters.get_mut(id.index()) {
            *counter = counter.saturating_add(1);
        }
        let control = control_text(number, trigger_rule(self.spec, def, rule.opener_element));
        let values = trigger_values(self.spec, def, &control, self.envelope);
        self.parts.clear();
        self.texts.clear();
        let syntax = self.header_syntax(&values);
        for value in values {
            if let Some(field) = value.field {
                let origin = ValueOrigin::Envelope { field };
                if value.checked {
                    self.check_delimiters(
                        syntax,
                        &origin,
                        &trigger,
                        value.element,
                        None,
                        &value.bytes,
                    );
                }
                if let Some(reason) = value.refused {
                    let shown = match field {
                        Field::Caller(EnvelopeField::Time) => time_display(self.envelope.time),
                        _ => date_display(self.envelope.date),
                    };
                    self.findings.push(Finding::NotWritable {
                        origin: origin.clone(),
                        place: ElementRef::simple(trigger.clone(), value.element),
                        value: shown,
                        reason,
                    });
                }
                self.traces.entry(value.element, None, Src::Field(field));
            }
            self.push_text(value.element, None, &value.bytes);
        }
        self.finish_segment_with(syntax, &trigger, None);
        control
    }

    /// The syntax an envelope segment is written and checked with. The segment
    /// that holds the delimiters has fixed-width elements and is read at fixed
    /// offsets before any release byte applies, so it is written and checked
    /// without one.
    fn header_syntax(&self, values: &[EnvelopeValue]) -> Syntax {
        let holds_delimiters = values
            .iter()
            .any(|value| value.field == Some(Field::Component));
        let mut syntax = self.syntax;
        if holds_delimiters {
            syntax.end.release = None;
        }
        syntax
    }

    /// Writes the segment a row gives, when it has a value or is required.
    fn row_segment(
        &mut self,
        id: LoopId,
        at: usize,
        segment: &SegmentPlan,
        table: usize,
        context: &Context,
    ) {
        let Some(row) = context.row(table) else {
            return;
        };
        let Some(data) = self.data.get(table) else {
            return;
        };
        let forced = self
            .layout
            .forced
            .get(id.index())
            .and_then(|forced| forced.get(at))
            .copied()
            .unwrap_or(false);
        let any = segment.elements.iter().any(|element| {
            matches!(element.value, ValueSource::Column { column } if data.cell(column, row) != Cell::Null)
        });
        if !forced && !any {
            return;
        }
        let spec = self.spec;
        let Some(occurrence) = spec.get(id).occurrences.get(segment.occurrence) else {
            return;
        };
        let id_bytes = occurrence.segment.as_slice();
        self.parts.clear();
        self.texts.clear();
        for element in &segment.elements {
            match &element.value {
                ValueSource::Column { column } => {
                    self.push_cell(
                        id_bytes,
                        element.element,
                        element.component,
                        table,
                        *column,
                        row,
                    );
                }
                ValueSource::Code(code) => {
                    self.push_text(element.element, element.component, code);
                }
                ValueSource::Group { .. } => {}
            }
        }
        self.finish_segment(id_bytes, Some((table, row)));
    }

    /// Writes the segments the rows of a table anchored on a segment give
    /// in this instance.
    fn repeat_segments(
        &mut self,
        id: LoopId,
        segment: &SegmentPlan,
        table: usize,
        context: &Context,
    ) {
        let (spec, all) = (self.spec, self.data);
        let (Some(data), Some(occurrence)) = (
            all.get(table),
            spec.get(id).occurrences.get(segment.occurrence),
        ) else {
            return;
        };
        let capacity = self.layout.capacity.get(table).copied().unwrap_or(1).max(1);
        let cut = Cut::new(data, segment, capacity);
        let mut rest = self.repeat_rows(id, table, context);
        while let Some((held, after)) = cut.first(rest) {
            self.repeat_segment(&occurrence.segment, segment, table, held);
            rest = after;
        }
    }

    /// Writes one segment from `held`, the rows of its element groups.
    fn repeat_segment(&mut self, id: &[u8], segment: &SegmentPlan, table: usize, held: &[usize]) {
        let repeat = self.tables.get(table).and_then(|def| def.repeat);
        let step = repeat.map_or(0, |repeat| repeat.step);
        self.parts.clear();
        self.texts.clear();
        for (group, &row) in held.iter().enumerate() {
            self.enter(table, row);
            for element in &segment.elements {
                let shift = group.saturating_mul(step);
                let position = element.element.saturating_add(shift);
                let component = element.component;
                match &element.value {
                    ValueSource::Group { column, .. } => {
                        self.push_cell(id, position, component, table, *column, row);
                    }
                    // The values outside the groups are written once.
                    _ if group > 0 => {}
                    ValueSource::Column { column } => {
                        self.push_cell(id, element.element, component, table, *column, row);
                    }
                    ValueSource::Code(code) => self.push_text(element.element, component, code),
                }
            }
        }
        self.parts
            .sort_by_key(|part| (part.element, part.component));
        self.finish_segment(id, held.first().map(|&first| (table, first)));
    }
}

impl<'a> Emitter<'a> {
    /// The rows of `table`, anchored on a segment of loop `id`, that go in
    /// the instance with `context`.
    fn repeat_rows(&self, id: LoopId, table: usize, context: &Context) -> &'a [usize] {
        let nest = self.nest;
        let owner = match self.loop_instances(id) {
            Some(Instances::Rows { table } | Instances::Inside { table }) => table,
            _ => return &[],
        };
        context
            .row(owner)
            .map_or(&[], |row| nest.repeat_rows(table, id.index(), row))
    }
}

/// How the rows of a table anchored on a segment are cut into segments.
struct Cut<'a> {
    data: &'a Data<'a>,
    /// The columns outside the element groups, whose change starts a segment.
    outside: Vec<usize>,
    /// How many groups one segment holds, 1 or more.
    capacity: usize,
}

impl<'a> Cut<'a> {
    fn new(data: &'a Data<'a>, segment: &SegmentPlan, capacity: usize) -> Self {
        let column = |value: &ValueSource| match value {
            ValueSource::Column { column } => Some(*column),
            _ => None,
        };
        let outside = (segment.elements.iter())
            .filter_map(|element| column(&element.value))
            .collect();
        Cut {
            data,
            outside,
            capacity,
        }
    }

    /// The rows of the first segment of `rows` and the rows after it; `None`
    /// when no row is left.
    fn first<'r>(&self, rows: &'r [usize]) -> Option<(&'r [usize], &'r [usize])> {
        let &first = rows.first()?;
        let held = (rows.iter())
            .take(self.capacity)
            .take_while(|&&row| self.same(first, row))
            .count();
        rows.split_at_checked(held.max(1))
    }

    /// Whether two rows are groups of one segment.
    fn same(&self, a: usize, b: usize) -> bool {
        let index = |row| self.data.segment.and_then(|column| column.get(row));
        index(a) == index(b)
            && (self.outside.iter())
                .all(|&column| self.data.cell(column, a) == self.data.cell(column, b))
    }
}
