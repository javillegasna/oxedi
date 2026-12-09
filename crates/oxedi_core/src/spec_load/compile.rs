//! Compilation of the `tables` section into table definitions.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use super::columns::{check_held, compile_column};
use super::error::SpecError;
use super::phi::compile_phi;
use super::table_error::TableDefError;
use super::{RepeatModel, TableModel};
use crate::message::render_key;
use crate::spec::{
    AUTOMATIC_COLUMNS, AutomaticTablesError, ColumnSource, EDGES_TABLE, LoopId, Repeat,
    ReservedTable, Spec, TableDef, TableKind, edges_table,
};

/// Compiles the `tables` section against the loops of `spec`, links every
/// table to the tables above it, then appends the automatic `edges` table,
/// which links no table and anchors on no loop.
pub(super) fn compile_tables(
    spec: &Spec,
    defs: &BTreeMap<String, TableModel>,
) -> Result<Vec<TableDef>, SpecError> {
    let mut tables = defs
        .iter()
        .map(|(name, def)| compile_table(spec, name, def))
        .collect::<Result<Vec<_>, _>>()?;
    link_tables(spec, &mut tables, 0)?;
    check_parents_of_one_name(spec, &tables)?;
    tables.push(edges_table());
    Ok(tables)
}

/// Refuses a table under a table anchored on loops of several names: the
/// ordinals of such a table's rows count each name apart, so the reference
/// column of a table below could not tell its rows apart. Every table above
/// is checked, not the parent alone: the tables above a table whose anchors
/// sit under several parents need not be one chain, so one of them may sit
/// above no other table that this checks.
fn check_parents_of_one_name(spec: &Spec, tables: &[TableDef]) -> Result<(), SpecError> {
    let refused = tables.iter().find_map(|table| {
        (table.ancestors.iter())
            .filter_map(|&above| tables.get(above))
            .find(|above| spec.anchors_several_names(above))
            .map(|parent| (table, parent))
    });
    let Some((table, parent)) = refused else {
        return Ok(());
    };
    let mut loops: Vec<String> = (parent.loops.iter())
        .map(|&id| spec.loop_name(id).to_string())
        .collect();
    // The copies of one name are listed together.
    loops.dedup();
    Err(SpecError::BadTable {
        table: table.name.clone(),
        column: None,
        reason: TableDefError::ParentOfSeveralNames {
            parent: parent.name.clone(),
            loops,
        },
    })
}

fn compile_table(spec: &Spec, name: &str, def: &TableModel) -> Result<TableDef, SpecError> {
    let mut build = TableBuild::new(spec, name, def);
    TABLE_STEPS.iter().try_for_each(|step| step(&mut build))?;
    Ok(build.table)
}

/// A table while it compiles: its inputs, and the definition the steps fill
/// in order.
struct TableBuild<'a> {
    spec: &'a Spec,
    name: &'a str,
    def: &'a TableModel,
    /// The table so far; each step sets the fields it owns.
    table: TableDef,
}

type TableStep = fn(&mut TableBuild<'_>) -> Result<(), SpecError>;

/// The table compile steps, in the order they run; the first error wins.
const TABLE_STEPS: [TableStep; 8] = [
    check_name,
    resolve_anchors,
    resolve_reference,
    resolve_segment,
    compile_repeat,
    check_anchors,
    compile_columns,
    compile_table_phi,
];

impl<'a> TableBuild<'a> {
    fn new(spec: &'a Spec, name: &'a str, def: &'a TableModel) -> Self {
        let table = TableDef {
            name: name.to_string(),
            reference: name.to_string(),
            loops: Vec::with_capacity(def.loops.len()),
            segment: None,
            repeat: None,
            occurrence: None,
            columns: Vec::with_capacity(def.columns.len()),
            parent: None,
            ancestors: Vec::new(),
            kind: TableKind::Declared,
            phi: Vec::new(),
            phi_seed: None,
            places: Vec::new(),
        };
        TableBuild {
            spec,
            name,
            def,
            table,
        }
    }

    fn fail(&self, reason: TableDefError) -> SpecError {
        SpecError::BadTable {
            table: self.name.to_string(),
            column: None,
            reason,
        }
    }
}

impl Repeat {
    /// Checks a table's `repeat`: it needs the table's `segment`, a 1-based
    /// `from` and a non-zero `step`.
    fn compile(raw: &RepeatModel, segment: Option<&[u8]>) -> Result<Repeat, TableDefError> {
        if segment.is_none() {
            return Err(TableDefError::RepeatWithoutSegment);
        }
        if raw.from == 0 {
            return Err(TableDefError::ZeroPosition { key: "repeat.from" });
        }
        if raw.step == 0 {
            return Err(TableDefError::ZeroStep);
        }
        Ok(Repeat {
            from: raw.from,
            step: raw.step,
        })
    }
}

fn check_name(build: &mut TableBuild<'_>) -> Result<(), SpecError> {
    if build.name.is_empty() {
        return Err(build.fail(TableDefError::EmptyName { what: "table name" }));
    }
    if build.name == EDGES_TABLE {
        return Err(build.fail(TableDefError::ReservedTable {
            name: build.name.to_string(),
        }));
    }
    if ReservedTable::of(build.name).is_some() {
        return Err(build.fail(TableDefError::ReservedTableName {
            name: build.name.to_string(),
        }));
    }
    Ok(())
}

/// Resolves the anchor loops, every copy of a loop under several parents
/// among them; a loop named twice is refused through a set of the ids seen
/// so far.
fn resolve_anchors(build: &mut TableBuild<'_>) -> Result<(), SpecError> {
    if build.def.loops.is_empty() {
        return Err(build.fail(TableDefError::NoLoops));
    }
    let mut seen = BTreeSet::new();
    for loop_name in &build.def.loops {
        let id = build.spec.loop_id(loop_name).ok_or_else(|| {
            build.fail(TableDefError::UnknownLoop {
                name: loop_name.clone(),
            })
        })?;
        if !seen.insert(id) {
            return Err(build.fail(TableDefError::DuplicateLoop {
                loop_name: loop_name.clone(),
            }));
        }
        build.table.loops.extend(build.spec.copies(id));
    }
    Ok(())
}

fn resolve_reference(build: &mut TableBuild<'_>) -> Result<(), SpecError> {
    let reference = build
        .def
        .reference
        .clone()
        .unwrap_or_else(|| build.name.to_string());
    if reference.is_empty() {
        return Err(build.fail(TableDefError::EmptyName { what: "ref" }));
    }
    if AUTOMATIC_COLUMNS.contains(&reference.as_str()) {
        return Err(build.fail(TableDefError::ReservedName { name: reference }));
    }
    if reference == EDGES_TABLE {
        return Err(build.fail(TableDefError::ReservedTable { name: reference }));
    }
    build.table.reference = reference;
    Ok(())
}

fn resolve_segment(build: &mut TableBuild<'_>) -> Result<(), SpecError> {
    build.table.segment = match build.def.segment.as_deref() {
        None => None,
        Some("") => {
            return Err(SpecError::EmptySegmentId {
                loop_name: None,
                key: format!("tables.{}.segment", render_key(build.name)),
            });
        }
        Some(id) => Some(id.as_bytes().to_vec()),
    };
    Ok(())
}

fn compile_repeat(build: &mut TableBuild<'_>) -> Result<(), SpecError> {
    let segment = build.table.segment.as_deref();
    build.table.repeat = build
        .def
        .repeat
        .as_ref()
        .map(|raw| Repeat::compile(raw, segment))
        .transpose()
        .map_err(|reason| build.fail(reason))?;
    Ok(())
}

/// A table on a segment needs every anchor to hold it; one without a segment
/// needs anchors none of which sits inside another.
fn check_anchors(build: &mut TableBuild<'_>) -> Result<(), SpecError> {
    let table = &build.table;
    let Some(anchor) = &table.segment else {
        return check_nested_anchors(build);
    };
    check_held(build.spec, &table.loops, anchor).map_err(|reason| build.fail(reason))
}

/// Reports the first anchor (in order) that is an ancestor of another anchor,
/// with the first anchor below it. One pass records, for every ancestor, the
/// first anchor under it; a lookup per anchor then finds the pair.
fn check_nested_anchors(build: &TableBuild<'_>) -> Result<(), SpecError> {
    let (spec, loops) = (build.spec, &build.table.loops);
    let mut below = BTreeMap::new();
    for (ancestor, inner) in loops
        .iter()
        .flat_map(|&inner| spec.ancestors(inner).into_iter().map(move |a| (a, inner)))
    {
        below.entry(ancestor).or_insert(inner);
    }
    match loops
        .iter()
        .find_map(|outer| below.get(outer).map(|inner| (*outer, *inner)))
    {
        Some((outer, inner)) => Err(build.fail(TableDefError::NestedAnchors {
            outer: spec.loop_name(outer).to_string(),
            inner: spec.loop_name(inner).to_string(),
        })),
        None => Ok(()),
    }
}

fn compile_columns(build: &mut TableBuild<'_>) -> Result<(), SpecError> {
    let TableBuild {
        spec,
        name,
        def,
        table,
    } = build;
    for (column, raw) in &def.columns {
        let source = compile_column(
            spec,
            name,
            column,
            raw,
            &table.loops,
            table.segment.as_deref(),
            table.repeat,
        )?;
        table.columns.push((column.clone(), source));
    }
    Ok(())
}

fn compile_table_phi(build: &mut TableBuild<'_>) -> Result<(), SpecError> {
    compile_phi(
        build.spec,
        &mut build.table,
        build.def.columns.values().map(|column| column.phi),
        build.def.phi_seed.as_deref(),
    )
}

/// Rejects a loop anchoring two tables without `segment` and a `ref` used
/// twice, then gives each table the tables above it: the tables anchored on
/// the loops above any of its anchors (from the anchor loop itself for a
/// table anchored on a segment, whose rows live inside that loop). Indices
/// count from `offset`, the position of `tables` in the spec's list.
pub(super) fn link_tables(
    spec: &Spec,
    tables: &mut [TableDef],
    offset: usize,
) -> Result<(), SpecError> {
    let anchored = anchored_tables(spec, tables)?;
    check_references(tables)?;
    for index in 0..tables.len() {
        let ancestors = tables_above(spec, &anchored, &tables[index]);
        check_reference_columns(tables, &tables[index], &ancestors)?;
        set_ancestors(&mut tables[index], &ancestors, offset);
    }
    Ok(())
}

/// Links the automatic tables as [`link_tables`] links declared ones. Each
/// loop table anchors every copy of one loop of its own, so no loop anchors
/// two tables and no `ref` repeats; what can fail is a column named like the
/// reference column of a table above.
pub(super) fn link_automatic(
    spec: &Spec,
    tables: &mut [TableDef],
    offset: usize,
) -> Result<(), AutomaticTablesError> {
    let mut anchored = vec![None; spec.loops().len()];
    let loop_tables = (tables.iter().enumerate()).filter(|(_, table)| table.segment.is_none());
    for (index, table) in loop_tables {
        for id in &table.loops {
            anchored[id.index()] = Some(index);
        }
    }
    for index in 0..tables.len() {
        let ancestors = tables_above(spec, &anchored, &tables[index]);
        if let Some((column, _)) = taken_reference(tables, &tables[index], &ancestors) {
            let (table, column) = (tables[index].name.clone(), column.clone());
            return Err(AutomaticTablesError::ReservedName { table, column });
        }
        set_ancestors(&mut tables[index], &ancestors, offset);
    }
    Ok(())
}

/// Gives `table` the tables above it, indices counted from `offset`; the
/// nearest is its parent.
fn set_ancestors(table: &mut TableDef, ancestors: &[usize], offset: usize) {
    table.ancestors = ancestors.iter().map(|&above| offset + above).collect();
    table.parent = table.ancestors.last().copied();
}

fn bad_table(table: &TableDef, column: Option<&str>, reason: TableDefError) -> SpecError {
    SpecError::BadTable {
        table: table.name.clone(),
        column: column.map(str::to_string),
        reason,
    }
}

/// The table each loop anchors without `segment`, by loop index, built once;
/// refuses a loop that anchors two.
fn anchored_tables(spec: &Spec, tables: &[TableDef]) -> Result<Vec<Option<usize>>, SpecError> {
    let mut anchored: Vec<Option<usize>> = vec![None; spec.loops().len()];
    let anchors = (tables.iter().enumerate())
        .filter(|(_, table)| table.segment.is_none())
        .flat_map(|(index, table)| table.loops.iter().map(move |&id| (index, id)));
    for (index, id) in anchors {
        if let Some(other) = anchored[id.index()] {
            let reason = TableDefError::SharedAnchor {
                loop_name: spec.loop_name(id).to_string(),
                other: tables[other].name.clone(),
            };
            return Err(bad_table(&tables[index], None, reason));
        }
        anchored[id.index()] = Some(index);
    }
    Ok(anchored)
}

/// Refuses a `ref` that an earlier table, in name order, already uses.
fn check_references(tables: &[TableDef]) -> Result<(), SpecError> {
    for (index, table) in tables.iter().enumerate() {
        let first = tables[..index]
            .iter()
            .find(|other| other.reference == table.reference);
        if let Some(first) = first {
            let reason = TableDefError::RefTaken {
                name: table.reference.clone(),
                table: first.name.clone(),
            };
            return Err(bad_table(table, None, reason));
        }
    }
    Ok(())
}

/// The tables above any anchor of `table`, each once, outermost first: each
/// chain of loops is walked up from its anchor, a table's distance is the
/// number of tables met before it on the chain, a table keeps its largest
/// distance, and the tables run by that distance, largest first, ties by
/// index. Counting tables, not loops, keeps the order of any one chain, so a
/// table above another on some chain comes before it.
fn tables_above(spec: &Spec, anchored: &[Option<usize>], table: &TableDef) -> Vec<usize> {
    let start = |anchor: LoopId| match table.segment {
        Some(_) => Some(anchor),
        None => spec.get(anchor).parent,
    };
    let mut found: Vec<(usize, usize)> = (table.loops.iter())
        .flat_map(|&anchor| {
            std::iter::successors(start(anchor), |&id| spec.get(id).parent)
                .filter_map(|id| anchored[id.index()])
                .enumerate()
                .map(|(distance, owner)| (owner, distance))
        })
        .collect();
    // Grouped by table, its largest distance first, so the dedup keeps it.
    found.sort_unstable_by_key(|&(owner, distance)| (owner, Reverse(distance)));
    found.dedup_by_key(|&mut (owner, _)| owner);
    found.sort_unstable_by_key(|&(owner, distance)| (Reverse(distance), owner));
    found.into_iter().map(|(owner, _)| owner).collect()
}

/// The first column of `table` named like the reference column of one of
/// `ancestors`.
fn taken_reference<'t>(
    tables: &[TableDef],
    table: &'t TableDef,
    ancestors: &[usize],
) -> Option<&'t (String, ColumnSource)> {
    (table.columns.iter())
        .find(|(column, _)| (ancestors.iter()).any(|&above| tables[above].reference == *column))
}

/// Refuses a column named like the reference column of a table above.
fn check_reference_columns(
    tables: &[TableDef],
    table: &TableDef,
    ancestors: &[usize],
) -> Result<(), SpecError> {
    match taken_reference(tables, table, ancestors) {
        Some((column, _)) => Err(bad_table(
            table,
            Some(column),
            TableDefError::ReservedName {
                name: column.clone(),
            },
        )),
        None => Ok(()),
    }
}
