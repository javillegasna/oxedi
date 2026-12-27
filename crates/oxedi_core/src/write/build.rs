//! Construction of a [`WritePlan`] from a spec: every table
//! column written at its compiled place, the loops each table gives instances to, and the checks
//! that refuse a spec whose tables cannot make a valid file.

use std::collections::BTreeMap;

use crate::spec::{
    AutomaticTablesError, ColumnPlace, ColumnSource, LoopDef, LoopId, LoopRead, OccurrenceDef,
    OccurrencePlace, Reading, Relation, Selector, Spec, TableDef, TableKind, Target, Unplaced,
};
use crate::vocabulary::Pick;

use super::codes::{implied_rest, landing};
use super::plan::{
    ElementPlan, Instances, LoopPlan, SegmentPlan, SegmentSource, ValueSource, WritePlan,
};
use super::refusal::{LoopWriter, PlanError, Refusal};
use super::required::add_qualifier;
use super::written::WrittenTables;

/// A refusal carried as the `Err` of a check, boxed to keep the `Result` small.
pub(super) type Refused = Box<Refusal>;

/// A column value that lands in one segment: which column, which repeat
/// and which element.
#[derive(Debug, Clone)]
pub(super) struct Entry {
    pub(super) table: usize,
    pub(super) column: usize,
    pub(super) pick: Pick,
    pub(super) element: usize,
    pub(super) component: Option<usize>,
}

/// The segments a loop's columns write, keyed by loop, occurrence, table and
/// the codes their `where` fixes beyond the occurrence's own qualifier.
pub(super) type Groups = BTreeMap<(usize, usize, usize, Codes), Vec<Entry>>;

/// `(1-based element position, code)` pairs a `where` fixes, by position.
pub(super) type Codes = Vec<(usize, Vec<u8>)>;

pub(super) struct Builder<'s> {
    pub(super) spec: &'s Spec,
    pub(super) tables: WrittenTables<'s>,
    pub(super) loops: Vec<LoopPlan>,
    pub(super) groups: Groups,
    pub(super) refusals: Vec<Refusal>,
    /// Tables refused for their anchor: their columns are not placed.
    pub(super) refused: Vec<usize>,
    /// `(table, anchor loop, segment)` of every table anchored on a segment.
    pub(super) repeats: Vec<(usize, LoopId, Vec<u8>)>,
}

impl WritePlan {
    /// Compiles the plan that writes `spec`'s declared tables back into a
    /// file, or every reason they cannot make a valid one.
    pub fn new(spec: &Spec) -> Result<WritePlan, PlanError> {
        Self::of(WrittenTables::declared(spec))
    }

    /// Compiles the plan of the tables a write given none reads; the outer
    /// error is why the spec has none.
    pub(crate) fn unnamed(
        spec: &Spec,
    ) -> Result<Result<WritePlan, PlanError>, AutomaticTablesError> {
        Ok(Self::of(WrittenTables::unnamed(spec)?))
    }

    /// Compiles the plan that writes `tables` back into a file.
    pub(super) fn of(tables: WrittenTables<'_>) -> Result<WritePlan, PlanError> {
        let mut builder = Builder::new(tables);
        builder.envelope();
        for (index, table) in tables.iter() {
            if builder.anchors_under_one_parent(index, table) && table.segment.is_none() {
                builder.anchor(index, table);
            }
        }
        for (index, table) in tables.iter() {
            match table.segment {
                Some(_) => builder.repeat_table(index, table),
                None => builder.loop_table(index, table),
            }
        }
        builder.segments();
        builder.implied();
        builder.repeats_placed();
        builder.required();
        builder.sort();
        if builder.refusals.is_empty() {
            Ok(WritePlan {
                loops: builder.loops,
            })
        } else {
            Err(PlanError {
                spec: tables.spec.name().to_string(),
                refusals: builder.refusals,
            })
        }
    }
}

impl<'s> Builder<'s> {
    /// A builder with every loop absent and nothing placed or refused yet.
    pub(super) fn new(tables: WrittenTables<'s>) -> Self {
        let spec = tables.spec;
        Builder {
            spec,
            tables,
            loops: vec![
                LoopPlan {
                    instances: Instances::Absent,
                    segments: Vec::new(),
                };
                spec.loops().len()
            ],
            groups: Groups::new(),
            refusals: Vec::new(),
            refused: Vec::new(),
            repeats: Vec::new(),
        }
    }
}

impl Builder<'_> {
    pub(super) fn table_name(&self, table: usize) -> String {
        self.tables.name(table)
    }

    pub(super) fn column_name(&self, table: usize, column: usize) -> String {
        self.tables.column_name(table, column)
    }

    pub(super) fn loop_name(&self, id: usize) -> String {
        self.spec
            .loops()
            .get(id)
            .map(|def| def.name.clone())
            .unwrap_or_default()
    }

    pub(super) fn occurrence(&self, id: usize, occurrence: usize) -> Option<&OccurrenceDef> {
        self.spec.loops().get(id)?.occurrences.get(occurrence)
    }

    /// The trigger and end of every loop with a `control` come from the
    /// envelope; a loop no table anchors gets its instances from it too.
    fn envelope(&mut self) {
        for (index, def) in self.spec.loops().iter().enumerate() {
            if def.control.is_none() {
                continue;
            }
            let Some(plan) = self.loops.get_mut(index) else {
                continue;
            };
            plan.instances = Instances::Envelope;
            match def.trigger_occurrence() {
                Some(occurrence) => plan.segments.push(SegmentPlan {
                    occurrence,
                    source: SegmentSource::Envelope,
                    elements: Vec::new(),
                }),
                None => self.refusals.push(Refusal::EnvelopeWithoutOccurrence {
                    loop_name: def.name.clone(),
                    trigger: Selector::trigger(&def.trigger),
                }),
            }
        }
    }

    /// Gives the loop `id` its instances from `kind`, or refuses the column
    /// when something else already gives them.
    fn give_instances(
        &mut self,
        id: LoopId,
        kind: Instances,
        table: usize,
        column: usize,
    ) -> Result<(), Refused> {
        // Every loop has a plan, so the missing case cannot happen and asks
        // nothing of the column.
        let Some(plan) = self.loops.get_mut(id.index()) else {
            return Ok(());
        };
        let writer = match plan.instances {
            Instances::Absent => {
                plan.instances = kind;
                return Ok(());
            }
            current if current == kind => return Ok(()),
            Instances::Envelope => LoopWriter::Envelope,
            Instances::Rows { table: other }
            | Instances::Inside { table: other }
            | Instances::Groups { table: other } => LoopWriter::Table(self.table_name(other)),
            Instances::Implied => return Ok(()),
        };
        Err(Box::new(Refusal::WrittenByAnotherTable {
            table: self.table_name(table),
            column: self.column_name(table, column),
            loop_name: self.spec.loop_name(id).to_string(),
            writer,
        }))
    }

    /// A table without a segment gives one instance of its anchor loop per
    /// row, or is refused when another table already gives that loop its
    /// rows, or when it anchors on loops of several names: nothing in a row
    /// says which of them it opens.
    fn anchor(&mut self, index: usize, table: &TableDef) {
        if self.spec.anchors_several_names(table) {
            self.refusals.push(Refusal::SeveralAnchorLoops {
                table: table.name.clone(),
                loops: table
                    .loops
                    .iter()
                    .map(|&id| self.spec.loop_name(id).to_string())
                    .collect(),
            });
            self.refused.push(index);
            return;
        }
        for &anchor in &table.loops {
            let Some(plan) = self.loops.get_mut(anchor.index()) else {
                continue;
            };
            match plan.instances {
                Instances::Rows { table: other } if other != index => {
                    self.refusals.push(Refusal::AnchoredByAnotherTable {
                        table: table.name.clone(),
                        loop_name: self.spec.loop_name(anchor).to_string(),
                        other: self.table_name(other),
                    });
                    self.refused.push(index);
                    return;
                }
                _ => plan.instances = Instances::Rows { table: index },
            }
        }
    }

    /// The columns of a table with one row per instance of its anchor loop
    /// (a table with several is refused by [`Builder::anchor`]). Each column
    /// lands through checks that return its refusal as a value.
    fn loop_table(&mut self, index: usize, table: &TableDef) {
        if self.refused.contains(&index) {
            return;
        }
        let writes = table
            .columns
            .iter()
            .zip(&table.places)
            .enumerate()
            .filter_map(|(column, (source, place))| ColumnWrite::of(column, source, place));
        for write in writes {
            if let Err(refusal) = self.land(index, table, &write) {
                self.refusals.push(*refusal);
            }
        }
    }

    /// Places one column of table `index` in its occurrence: the group entry
    /// of the segment it writes, and the instances its loop needs.
    fn land(
        &mut self,
        index: usize,
        table: &TableDef,
        write: &ColumnWrite<'_>,
    ) -> Result<(), Refused> {
        self.reads_one_parent(table, write.name, write.reads)?;
        for read in write.reads {
            self.land_in(index, table, write, read)?;
        }
        Ok(())
    }

    /// Places a column in one of the copies of the loop it reads.
    fn land_in(
        &mut self,
        index: usize,
        table: &TableDef,
        write: &ColumnWrite<'_>,
        read: &LoopRead,
    ) -> Result<(), Refused> {
        let reader = read.loop_id;
        let (at, codes) = self.occurrence_of(table, write, read)?;
        if self.spec.get(reader).is_envelope_trigger(at) {
            return self.envelope_column(table, write, reader, at);
        }
        if let Some(kind) = instances(write.relation, index) {
            self.give_instances(reader, kind, index, write.column)?;
        }
        self.groups
            .entry((reader.index(), at, index, codes))
            .or_default()
            .push(Entry {
                table: index,
                column: write.column,
                pick: write.pick,
                element: write.element,
                component: write.component,
            });
        Ok(())
    }

    /// The occurrence a column writes and the codes left to fix once its
    /// qualifier is taken out: where the column's compiled place lands.
    fn occurrence_of(
        &self,
        table: &TableDef,
        write: &ColumnWrite<'_>,
        read: &LoopRead,
    ) -> Result<(usize, Codes), Refused> {
        let reader = read.loop_id;
        let def = self.spec.get(reader);
        match landing(def, read.place, write.segment) {
            Ok(at) => Ok((at, implied_rest(def, at, write.conditions))),
            Err(candidates) => Err(Box::new(Refusal::AmbiguousSource {
                table: table.name.clone(),
                column: Some(write.name.to_string()),
                loop_name: self.spec.loop_name(reader).to_string(),
                source: Selector::conditioned(write.segment, write.conditions),
                candidates,
            })),
        }
    }

    /// A column that reads the segment an envelope loop's `control` writes:
    /// refused in a declared table and not written from an automatic one,
    /// which holds every element of the file.
    fn envelope_column(
        &self,
        table: &TableDef,
        write: &ColumnWrite<'_>,
        reader: LoopId,
        at: usize,
    ) -> Result<(), Refused> {
        if table.kind == TableKind::Automatic {
            return Ok(());
        }
        let def = self.spec.get(reader);
        Err(Box::new(Refusal::EnvelopeColumn {
            table: table.name.clone(),
            column: write.name.to_string(),
            loop_name: def.name.clone(),
            occurrence: def
                .occurrences
                .get(at)
                .map(|o| o.name.clone())
                .unwrap_or_default(),
        }))
    }

    /// A table with one row per element group of a segment in its anchor loops.
    fn repeat_table(&mut self, index: usize, table: &TableDef) {
        let Some(segment) = &table.segment else {
            return;
        };
        if self.refused.contains(&index) {
            return;
        }
        let from = table.repeat.map_or(1, |repeat| repeat.from);
        let elements: Vec<ElementPlan> = table
            .places
            .iter()
            .enumerate()
            .filter_map(|(column, place)| written_element(column, place.target, from))
            .collect();
        for &anchor in &table.loops {
            self.repeats.push((index, anchor, segment.clone()));
            let def = self.spec.get(anchor);
            match landing(def, segment_place(def, table, segment), segment) {
                Ok(at) => self.repeat_segment(index, anchor, at, elements.clone()),
                Err(candidates) => self.refusals.push(Refusal::AmbiguousSource {
                    table: table.name.clone(),
                    column: None,
                    loop_name: def.name.clone(),
                    source: Selector::conditioned(segment, &[]),
                    candidates,
                }),
            }
        }
    }

    /// Adds the segment of table `index`'s rows to occurrence `at` of its
    /// anchor loop, with the qualifier the occurrence fixes.
    fn repeat_segment(
        &mut self,
        index: usize,
        anchor: LoopId,
        at: usize,
        elements: Vec<ElementPlan>,
    ) {
        let mut plan = SegmentPlan {
            occurrence: at,
            source: SegmentSource::Repeat { table: index },
            elements,
        };
        if let Some(occurrence) = self.occurrence(anchor.index(), at) {
            add_qualifier(&mut plan, occurrence);
        }
        self.check_codes(anchor.index(), &plan, index, None);
        if let Some(loop_plan) = self.loops.get_mut(anchor.index()) {
            loop_plan.segments.push(plan);
        }
    }
}

/// The occurrence of `def` the rows of `table`, anchored on `segment`, are
/// written in: the one the table names, else the one its segment chooses.
fn segment_place(def: &LoopDef, table: &TableDef, segment: &[u8]) -> OccurrencePlace {
    let Some(name) = &table.occurrence else {
        return def.place_of(segment, &[]);
    };
    def.occurrence_named(name).map_or(
        OccurrencePlace::Unplaced(Unplaced::NoOccurrence),
        OccurrencePlace::Named,
    )
}

/// The element a column of a table anchored on a segment is written in; the
/// segment's index is written nowhere. `from` is the 1-based element a
/// repeat's first group starts at.
fn written_element(column: usize, target: Target, from: usize) -> Option<ElementPlan> {
    match target {
        Target::Element { element, component } => Some(ElementPlan {
            element,
            component,
            value: ValueSource::Column { column },
        }),
        Target::List { element } => Some(ElementPlan {
            element,
            component: None,
            value: ValueSource::Column { column },
        }),
        Target::Group { offset, component } => Some(ElementPlan {
            element: from.saturating_add(offset),
            component,
            value: ValueSource::Group { column, offset },
        }),
        Target::Index => None,
    }
}

/// A column of a loop table, as it is written: where it reads, in which
/// segment and element.
struct ColumnWrite<'s> {
    column: usize,
    name: &'s str,
    /// The copies of the loop the column reads, one per lineage in line with
    /// the anchor.
    reads: &'s [LoopRead],
    relation: Relation,
    segment: &'s [u8],
    conditions: &'s [(usize, Vec<u8>)],
    pick: Pick,
    element: usize,
    component: Option<usize>,
}

impl<'s> ColumnWrite<'s> {
    /// The column at `column`, when it is an element of a loop table with a
    /// loop to read; segment indexes write nothing, and loading refuses a
    /// named occurrence a reading loop lacks, so a column with no read is
    /// not an element column.
    fn of(
        column: usize,
        (name, source): &'s (String, ColumnSource),
        place: &'s ColumnPlace,
    ) -> Option<ColumnWrite<'s>> {
        let ColumnSource::Element {
            segment,
            conditions,
            pick,
            element,
            component,
            ..
        } = source
        else {
            return None;
        };
        let Reading::Watch { relation, reads } = &place.reading else {
            return None;
        };
        Some(ColumnWrite {
            column,
            name,
            reads,
            relation: *relation,
            segment,
            conditions,
            pick: *pick,
            element: *element,
            component: *component,
        })
    }
}

/// How the loop a column reads gets its instances: a column that names no
/// loop gives none; one at or below the anchor gives them per row; one above
/// it, per group of rows.
pub(super) fn instances(relation: Relation, table: usize) -> Option<Instances> {
    match relation {
        Relation::Anchor => None,
        Relation::Inside => Some(Instances::Inside { table }),
        Relation::Above { .. } => Some(Instances::Groups { table }),
    }
}
