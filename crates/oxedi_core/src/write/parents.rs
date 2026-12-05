//! The refusal of a table or column that writes a loop under several
//! parents: nothing in a row says under which parent it goes.

use crate::spec::{LoopId, Spec, TableDef};

use super::build::Builder;
use super::refusal::Refusal;

impl Builder<'_> {
    /// Whether every anchor loop of table `index` sits under one parent;
    /// otherwise refuses the table, naming the first that does not, so none
    /// of its rows or columns is placed.
    pub(super) fn anchors_under_one_parent(&mut self, index: usize, table: &TableDef) -> bool {
        let found = (table.loops.iter()).find_map(|&id| Some((id, listed_parents(self.spec, id)?)));
        let Some((anchor, (listed, parents))) = found else {
            return true;
        };
        let refusal = self.several_parents(table, None, anchor, listed, parents);
        self.refusals.push(refusal);
        self.refused.push(index);
        false
    }

    /// The refusal of table `table` (or of its `column`) writing loop `id`,
    /// which the parent list of `listed` puts under `parents`.
    pub(super) fn several_parents(
        &self,
        table: &TableDef,
        column: Option<&str>,
        id: LoopId,
        listed: LoopId,
        parents: Vec<String>,
    ) -> Refusal {
        Refusal::LoopUnderSeveralParents {
            table: table.name.clone(),
            column: column.map(str::to_string),
            loop_name: self.spec.loop_name(id).to_string(),
            inside: (listed != id).then(|| self.spec.loop_name(listed).to_string()),
            parents,
        }
    }
}

/// The loop whose parent list copies loop `id`, `id` itself or its nearest
/// such ancestor, with the names of its parents; `None` when `id` has one
/// copy. Every copied loop has such a loop, since a list of one parent makes
/// one copy.
pub(super) fn listed_parents(spec: &Spec, id: LoopId) -> Option<(LoopId, Vec<String>)> {
    spec.copies(id).nth(1)?;
    let mut at = id;
    loop {
        let parents = parent_names(spec, at);
        if parents.len() > 1 {
            return Some((at, parents));
        }
        at = spec.get(at).parent?;
    }
}

/// The names of the parents of every copy of loop `id`, each once, in the
/// order of the copies.
fn parent_names(spec: &Spec, id: LoopId) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for parent in spec.copies(id).filter_map(|copy| spec.get(copy).parent) {
        let name = spec.loop_name(parent);
        if !names.iter().any(|known| known == name) {
            names.push(name.to_string());
        }
    }
    names
}
