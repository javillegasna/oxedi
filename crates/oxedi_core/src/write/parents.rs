//! The refusal of a declared table or column that writes a loop under several
//! parents: nothing says that its row carries a reference to each. A row of
//! an automatic table does, and goes under the nearest parent it refers to.

use crate::spec::{LoopId, LoopRead, Spec, TableDef, TableKind};

use super::build::{Builder, Refused};
use super::refusal::Refusal;

impl Builder<'_> {
    /// Whether every anchor loop of declared table `index` sits under one
    /// parent; otherwise refuses the table, naming the first that does not,
    /// so none of its rows or columns is placed.
    pub(super) fn anchors_under_one_parent(&mut self, index: usize, table: &TableDef) -> bool {
        if table.kind == TableKind::Automatic {
            return true;
        }
        let found = (table.loops.iter()).find_map(|&id| Some((id, listed_parents(self.spec, id)?)));
        let Some((anchor, (listed, parents))) = found else {
            return true;
        };
        let refusal = self.several_parents(table, None, anchor, listed, parents);
        self.refusals.push(refusal);
        self.refused.push(index);
        false
    }

    /// Refuses column `name` of a declared table when it reads several copies
    /// of a loop; one that reads one copy writes the lineage it reads.
    pub(super) fn reads_one_parent(
        &self,
        table: &TableDef,
        name: &str,
        reads: &[LoopRead],
    ) -> Result<(), Refused> {
        let [first, _, ..] = reads else {
            return Ok(());
        };
        if table.kind == TableKind::Automatic {
            return Ok(());
        }
        let reader = first.loop_id;
        listed_parents(self.spec, reader).map_or(Ok(()), |(listed, parents)| {
            let refusal = self.several_parents(table, Some(name), reader, listed, parents);
            Err(Box::new(refusal))
        })
    }

    /// The refusal of table `table` (or of its `column`) writing loop `id`,
    /// which the parent list of `listed` puts under `parents`.
    fn several_parents(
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
fn listed_parents(spec: &Spec, id: LoopId) -> Option<(LoopId, Vec<String>)> {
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
