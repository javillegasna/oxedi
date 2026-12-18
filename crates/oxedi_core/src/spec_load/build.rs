//! Construction of a [`Spec`] from JSON, and why a version declaration is rejected.
//!
//! A spec compiles as a pipeline: `STEPS` runs in order over a `Build`, one
//! step per section or structural check, each reading what the steps before
//! it built.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use super::balance::compile_balancing;
use super::blocks::compile_block;
use super::build_copies::plan_copies;
use super::build_loops::{check_control_fields, compile_loop, held_segments};
use super::build_occurrences::{check_trigger, compile_occurrences};
use super::compile::compile_tables;
use super::default_table::compile_default_table;
use super::derive::check_loop_names;
use super::error::SpecError;
use super::exposure::{exposures, refuse_clear, take_exposures};
use super::hierarchy::compile_hierarchy;
use super::model::{SegmentModel, SpecModel, VersionModel};
use super::places::place_columns;
use super::segments::compile_elements;
use super::syntax::compile_syntax;
use crate::spec::{
    DeclaredVersion, LoopDef, LoopId, OccurrenceIndex, ReadIndex, SegmentDef, Spec, Trigger,
};

/// How two sibling triggers relate.
enum Relation<'t> {
    /// Different segments, a position both test whose code sets are disjoint,
    /// or tested positions one trigger's contain: the engine prefers the
    /// trigger testing more positions and the other is the catch-all.
    Apart,
    /// At `element`, a position both test, the code sets share `code` (the
    /// first by bytes) but differ: a segment with that code opens either.
    SharedCode { element: usize, code: &'t [u8] },
    /// The same trigger.
    Same,
    /// One segment can satisfy both and neither is more specific.
    Overlap,
}

/// The codes two siblings select at one position both test, each sorted by
/// bytes.
struct Shared<'t> {
    element: usize,
    a: Vec<&'t [u8]>,
    b: Vec<&'t [u8]>,
}

impl<'t> Shared<'t> {
    /// The code sets of `a` and `b` at every position both test, in position
    /// order.
    fn between(a: &'t Trigger, b: &'t Trigger) -> Vec<Shared<'t>> {
        (a.positions().into_iter())
            .filter_map(|element| {
                let (codes_a, codes_b) = (a.codes_at(element)?, b.codes_at(element)?);
                Some(Shared {
                    element,
                    a: codes_a,
                    b: codes_b,
                })
            })
            .collect()
    }

    /// The first code, by bytes, both sets hold; `None` when they are disjoint.
    fn first_common(&self) -> Option<&'t [u8]> {
        self.a.iter().copied().find(|code| self.b.contains(code))
    }

    /// `true` when no code is in both sets.
    fn disjoint(&self) -> bool {
        self.first_common().is_none()
    }

    /// The first common code of two sets that share one but differ.
    fn overlap(&self) -> Option<Relation<'t>> {
        let code = self.first_common().filter(|_| self.a != self.b)?;
        let element = self.element;
        Some(Relation::SharedCode { element, code })
    }
}

impl<'t> Relation<'t> {
    /// Compares the code sets at each position both triggers test (a
    /// condition is a set of one): a disjoint position keeps them apart,
    /// sets that share a code but differ are an error, and when every shared
    /// set is equal the tested positions decide.
    fn of(a: &'t Trigger, b: &'t Trigger) -> Relation<'t> {
        if a.segment != b.segment {
            return Relation::Apart;
        }
        let shared = Shared::between(a, b);
        if shared.iter().any(Shared::disjoint) {
            return Relation::Apart;
        }
        (shared.iter().find_map(Shared::overlap)).unwrap_or_else(|| Relation::by_positions(a, b))
    }

    /// Two triggers that select the same codes wherever both test: the same
    /// trigger, one whose tested positions the other's contain (the other is
    /// the catch-all), or neither, so one segment can satisfy both.
    fn by_positions(a: &Trigger, b: &Trigger) -> Relation<'t> {
        let covers = |big: &Trigger, small: &Trigger| {
            (small.positions().into_iter()).all(|element| big.codes_at(element).is_some())
        };
        if a == b {
            Relation::Same
        } else if covers(a, b) || covers(b, a) {
            Relation::Apart
        } else {
            Relation::Overlap
        }
    }
}

/// Every pair of `siblings`, in spec order.
fn sibling_pairs(siblings: &[LoopId]) -> impl Iterator<Item = (LoopId, LoopId)> + '_ {
    siblings
        .iter()
        .enumerate()
        .flat_map(|(i, &first)| siblings[i + 1..].iter().map(move |&second| (first, second)))
}

/// A spec while it compiles, and the model every step reads.
struct Build<'m> {
    spec: Spec,
    /// The spec as its model reads it, keys in name order.
    model: &'m SpecModel,
}

type Step = fn(&mut Build<'_>) -> Result<(), SpecError>;

/// The compile steps, in the order they run.
const STEPS: [Step; 17] = [
    compile_loop_headers,
    link_loops,
    compile_segment_section,
    compile_hierarchy_section,
    compile_block_section,
    check_control_fields_step,
    compile_loop_occurrences,
    index_occurrences,
    compile_version_section,
    check_trigger_ambiguity,
    compile_table_section,
    check_loop_names_step,
    compile_place_section,
    classify_by_block_section,
    index_reads,
    compile_balancing_section,
    compile_default_table_section,
];

impl Spec {
    /// Loads and validates a spec from JSON text.
    pub fn from_json(json: &str) -> Result<Spec, SpecError> {
        SpecModel::from_json(json).and_then(|model| model.compile())
    }

    /// Compiles `model`.
    pub(in crate::spec_load) fn build(model: &SpecModel) -> Result<Spec, SpecError> {
        let mut build = Build::new(model)?;
        STEPS.iter().try_for_each(|step| step(&mut build))?;
        Ok(build.spec)
    }

    /// The first pair of sibling loops, in spec order, whose triggers cannot be told apart.
    fn check_ambiguity(&self) -> Result<(), SpecError> {
        let groups = std::iter::once(self.roots.as_slice())
            .chain(self.loops.iter().map(|def| def.children.as_slice()));
        let conflict = groups
            .flat_map(sibling_pairs)
            .find_map(|(first, second)| self.conflict(first, second));
        conflict.map_or(Ok(()), Err)
    }

    /// The error for two sibling loops whose triggers cannot be told apart.
    fn conflict(&self, first: LoopId, second: LoopId) -> Option<SpecError> {
        let (a, b) = (&self.loops[first.0], &self.loops[second.0]);
        let parent = || a.parent.map(|parent| self.loops[parent.0].name.clone());
        match Relation::of(&a.trigger, &b.trigger) {
            Relation::Apart => None,
            Relation::SharedCode { element, code } => Some(SpecError::OverlappingCodes {
                parent: parent(),
                a: a.name.clone(),
                b: b.name.clone(),
                segment: lossy(&a.trigger.segment).into(),
                element,
                code: lossy(code).into(),
            }),
            Relation::Same => Some(SpecError::AmbiguousTrigger {
                first: a.name.clone(),
                second: b.name.clone(),
                parent: parent(),
                trigger: Box::new(a.trigger.clone()),
            }),
            Relation::Overlap => Some(SpecError::OverlappingTriggers {
                parent: parent(),
                a: a.name.clone(),
                b: b.name.clone(),
                trigger_a: Box::new(a.trigger.clone()),
                trigger_b: Box::new(b.trigger.clone()),
            }),
        }
    }
}

/// The bytes as text, with U+FFFD for what is not UTF-8.
fn lossy(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

impl<'m> Build<'m> {
    /// The spec's name and an empty structure, or why the spec declares no loops.
    fn new(model: &'m SpecModel) -> Result<Build<'m>, SpecError> {
        if model.loops.is_empty() {
            return Err(SpecError::NoLoops {
                spec_name: model.name.clone(),
            });
        }
        Ok(Build {
            spec: Spec {
                name: model.name.clone(),
                loops: Vec::new(),
                first_copies: Vec::new(),
                occurrence_index: OccurrenceIndex::default(),
                roots: Vec::new(),
                segments: BTreeMap::new(),
                hierarchies: BTreeMap::new(),
                blocks: Vec::new(),
                tables: Vec::new(),
                every: OnceLock::new(),
                reads: ReadIndex::default(),
                balancing: Vec::new(),
                default_table: None,
                version: None,
            },
            model,
        })
    }
}

/// Compiles each copy the plan lists, in id order. A copy's name is a key of
/// the model's loops, so the lookup by name holds.
fn compile_loop_headers(build: &mut Build<'_>) -> Result<(), SpecError> {
    let model = build.model;
    build.spec.loops = plan_copies(model)?
        .into_iter()
        .map(|copy| compile_loop(&model.loops[copy.name], copy))
        .collect::<Result<_, _>>()?;
    build.spec.first_copies = first_copies(&build.spec.loops);
    Ok(())
}

/// Per loop, the first id of the contiguous run of copies its name belongs to.
fn first_copies(loops: &[LoopDef]) -> Vec<LoopId> {
    let mut first = 0;
    (loops.iter().enumerate())
        .map(|(index, def)| {
            if loops[first].name != def.name {
                first = index;
            }
            LoopId(first)
        })
        .collect()
}

/// Gives each loop its children and the spec its top-level loops.
fn link_loops(build: &mut Build<'_>) -> Result<(), SpecError> {
    let spec = &mut build.spec;
    let parents: Vec<Option<LoopId>> = spec.loops.iter().map(|def| def.parent).collect();
    for (index, parent) in parents.into_iter().enumerate() {
        match parent {
            Some(parent) => spec.loops[parent.0].children.push(LoopId(index)),
            None => spec.roots.push(LoopId(index)),
        }
    }
    Ok(())
}

fn compile_segment_section(build: &mut Build<'_>) -> Result<(), SpecError> {
    build.spec.segments = build
        .model
        .segments
        .iter()
        .map(|(id, def)| compile_segment(id, def))
        .collect::<Result<_, _>>()?;
    Ok(())
}

fn compile_segment(id: &str, def: &SegmentModel) -> Result<(Vec<u8>, SegmentDef), SpecError> {
    if id.is_empty() {
        return Err(SpecError::EmptySegmentId {
            loop_name: None,
            key: "segments.\"\"".into(),
        });
    }
    let elements = compile_elements(id, &def.elements, None)?;
    let syntax = compile_syntax(id, &def.syntax, &elements)?;
    Ok((id.as_bytes().to_vec(), SegmentDef { elements, syntax }))
}

/// Compiles the hierarchy of each segment that declares one. The positions
/// it may name are those of the segment's elements as the model holds them,
/// the positions the segment step compiled.
fn compile_hierarchy_section(build: &mut Build<'_>) -> Result<(), SpecError> {
    build.spec.hierarchies = (build.model.segments.iter())
        .filter_map(|(id, def)| Some((id, def.hierarchy.as_ref()?, &def.elements)))
        .map(|(id, model, elements)| {
            let hierarchy = compile_hierarchy(id, model, elements)?;
            Ok((id.as_bytes().to_vec(), hierarchy))
        })
        .collect::<Result<_, SpecError>>()?;
    Ok(())
}

/// Compiles each block, in name order, against the segments the spec compiled.
fn compile_block_section(build: &mut Build<'_>) -> Result<(), SpecError> {
    build.spec.blocks = (build.model.blocks.iter())
        .map(|(name, block)| {
            compile_block(name, block, &build.spec.segments).map_err(|reason| SpecError::BadBlock {
                key: format!("blocks.{name}"),
                reason,
            })
        })
        .collect::<Result<_, _>>()?;
    Ok(())
}

fn compile_loop_occurrences(build: &mut Build<'_>) -> Result<(), SpecError> {
    let spec = &mut build.spec;
    for compiled in &mut spec.loops {
        let (name, def) = (&compiled.name, &build.model.loops[&compiled.name]);
        compiled.occurrences =
            compile_occurrences(name, &def.occurrences, &spec.segments, &spec.blocks)?;
        check_trigger(name, &compiled.occurrences, &compiled.trigger)?;
        compiled.segments = held_segments(compiled);
    }
    Ok(())
}

fn index_occurrences(build: &mut Build<'_>) -> Result<(), SpecError> {
    build.spec.occurrence_index = OccurrenceIndex::build(&build.spec.loops);
    Ok(())
}

fn compile_version_section(build: &mut Build<'_>) -> Result<(), SpecError> {
    build.spec.version = build
        .model
        .version
        .as_ref()
        .map(|raw| compile_version(raw, &build.model.segments))
        .transpose()?;
    Ok(())
}

fn check_control_fields_step(build: &mut Build<'_>) -> Result<(), SpecError> {
    check_control_fields(&build.spec)
}

fn check_trigger_ambiguity(build: &mut Build<'_>) -> Result<(), SpecError> {
    build.spec.check_ambiguity()
}

fn compile_table_section(build: &mut Build<'_>) -> Result<(), SpecError> {
    let spec = &build.spec;
    build.spec.tables = compile_tables(spec, &build.model.tables)?;
    Ok(())
}

fn check_loop_names_step(build: &mut Build<'_>) -> Result<(), SpecError> {
    check_loop_names(&build.spec)
}

fn compile_place_section(build: &mut Build<'_>) -> Result<(), SpecError> {
    let places = place_columns(&build.spec, build.spec.tables());
    for (def, places) in build.spec.tables.iter_mut().zip(places) {
        def.places = places;
    }
    Ok(())
}

/// Gives the declared columns no one classified what the party block says
/// of them, after refusing a `clear` the package wrote where the block masks.
fn classify_by_block_section(build: &mut Build<'_>) -> Result<(), SpecError> {
    let spec = &build.spec;
    let said: Vec<_> = (spec.tables().iter())
        .map(|table| exposures(spec, table))
        .collect();
    for (table, said) in spec.tables().iter().zip(&said) {
        refuse_clear(table, said)?;
    }
    for (table, said) in build.spec.tables.iter_mut().zip(said) {
        take_exposures(table, said);
    }
    Ok(())
}

fn index_reads(build: &mut Build<'_>) -> Result<(), SpecError> {
    build.spec.reads = ReadIndex::build(&build.spec, build.spec.tables(), 0);
    Ok(())
}

fn compile_balancing_section(build: &mut Build<'_>) -> Result<(), SpecError> {
    let spec = &build.spec;
    build.spec.balancing = compile_balancing(spec, &build.model.balancing)?;
    Ok(())
}

fn compile_default_table_section(build: &mut Build<'_>) -> Result<(), SpecError> {
    build.spec.default_table =
        compile_default_table(&build.spec, build.model.default_table.clone())?;
    Ok(())
}

/// Why a spec's `version` was rejected.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum VersionError {
    /// `element` is 0.
    ZeroElement,
    /// `values` is an empty list.
    NoValues,
    /// `values` is left out and the declared element lists no codes.
    NoCodes {
        /// The segment the version declares.
        segment: String,
        /// The 1-based element the version declares.
        element: usize,
    },
    /// A value is the empty string.
    EmptyValue {
        /// The value's 0-based index in `values` as written.
        index: usize,
    },
    /// A value is listed more than once.
    DuplicateValue {
        /// The value as written.
        value: String,
        /// 0-based index of its first listing.
        first: usize,
        /// 0-based index of its repeat.
        second: usize,
    },
}

/// The values a version lists: those written, else the codes of the declared
/// element, in the order written.
fn values_source<'a>(
    raw: &'a VersionModel,
    segments: &'a BTreeMap<String, SegmentModel>,
) -> Result<&'a [String], VersionError> {
    let codes = segments
        .get(&raw.segment)
        .and_then(|segment| segment.elements.get(&raw.element))
        .and_then(|element| element.codes.as_deref());
    raw.values
        .as_deref()
        .or(codes)
        .ok_or_else(|| VersionError::NoCodes {
            segment: raw.segment.clone(),
            element: raw.element,
        })
}

/// The values a version covers, checked: not empty, none empty, none twice.
fn version_values<'a>(
    raw: &'a VersionModel,
    segments: &'a BTreeMap<String, SegmentModel>,
) -> Result<&'a [String], VersionError> {
    let values = values_source(raw, segments)?;
    if values.is_empty() {
        return Err(VersionError::NoValues);
    }
    if let Some(index) = values.iter().position(String::is_empty) {
        return Err(VersionError::EmptyValue { index });
    }
    let mut seen = std::collections::HashMap::with_capacity(values.len());
    for (second, value) in values.iter().enumerate() {
        if let Some(first) = seen.insert(value.as_str(), second) {
            return Err(VersionError::DuplicateValue {
                value: value.clone(),
                first,
                second,
            });
        }
    }
    Ok(values)
}

/// Validates a spec's `version`. Values left out are the codes of the declared
/// element, in the order written.
fn compile_version(
    raw: &VersionModel,
    segments: &BTreeMap<String, SegmentModel>,
) -> Result<DeclaredVersion, SpecError> {
    if raw.segment.is_empty() {
        return Err(SpecError::EmptySegmentId {
            loop_name: None,
            key: "version.segment".into(),
        });
    }
    let bad = |reason| SpecError::BadVersion { reason };
    if raw.element == 0 {
        return Err(bad(VersionError::ZeroElement));
    }
    let values = version_values(raw, segments).map_err(bad)?;
    Ok(DeclaredVersion {
        segment: raw.segment.as_bytes().to_vec(),
        element: raw.element,
        values: values.iter().map(|v| v.as_bytes().to_vec()).collect(),
    })
}
