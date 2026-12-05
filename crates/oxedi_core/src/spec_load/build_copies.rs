//! The copy plan: the compiled loops a model becomes. A loop under several
//! parents compiles to one copy under each copy of each parent, so its whole
//! subtree is copied with it, every copy keeping the loop's name; the
//! compiled spec stays a tree.

use std::collections::BTreeMap;

use super::build_loops::sorted_once;
use super::error::SpecError;
use super::model::{ElementEntryModel, LoopModel, OccurrenceModel, SpecModel};
use crate::spec::LoopId;

/// The most loops a compiled spec holds, copies included. Copies multiply
/// down the tree, so a few parent lists can ask for millions of loops.
pub(super) const MAX_COMPILED_LOOPS: usize = 4_096;

/// The most a compiled spec's loops may weigh, copies included, each copy
/// weighing what it compiles again (see [`copy_weight`]). Copies multiply
/// what a loop carries, so a spec under [`MAX_COMPILED_LOOPS`] can still ask
/// for millions of occurrences. The built-in 837P weighs under 2,000.
pub(super) const MAX_COMPILED_WEIGHT: usize = 65_536;

/// One compiled loop: the model loop it copies and, for a loop with a
/// parent, the copy of the parent it sits under.
pub(super) struct LoopCopy<'m> {
    /// The loop's name, the key of its model.
    pub(super) name: &'m str,
    /// The id of the parent's copy; `None` for a top loop.
    pub(super) parent: Option<LoopId>,
    /// The parent's name, the key of the copy's entry in the loop's
    /// `under`; `None` for a top loop.
    pub(super) under: Option<&'m str>,
}

/// The loops of the model by name index, each with its parents' indexes in
/// the order its `parent` lists them.
struct ParentGraph<'m> {
    names: Vec<&'m str>,
    parents: Vec<Vec<usize>>,
    weights: Vec<usize>,
}

/// The loops and the weight the copies counted so far take.
#[derive(Default)]
struct Budget {
    loops: usize,
    weight: usize,
}

impl Budget {
    /// Takes `count` copies of a loop that weighs `weight` each, `None` when
    /// their sum passed `usize`, and gives the count back; the error for
    /// `loop_name` when that takes the loops past [`MAX_COMPILED_LOOPS`] or
    /// the weight past [`MAX_COMPILED_WEIGHT`]. Every sum and product is
    /// checked, so none can wrap.
    fn take(
        &mut self,
        loop_name: &str,
        count: Option<usize>,
        weight: usize,
    ) -> Result<usize, SpecError> {
        let loops = count.and_then(|count| self.loops.checked_add(count));
        let (Some(count), Some(loops @ ..=MAX_COMPILED_LOOPS)) = (count, loops) else {
            return Err(SpecError::TooManyCopies {
                loop_name: loop_name.to_string(),
                limit: MAX_COMPILED_LOOPS,
            });
        };
        let weighed = count.checked_mul(weight);
        let total = weighed.and_then(|weighed| self.weight.checked_add(weighed));
        let Some(total @ ..=MAX_COMPILED_WEIGHT) = total else {
            return Err(SpecError::CopiesTooLarge {
                loop_name: loop_name.to_string(),
                limit: MAX_COMPILED_WEIGHT,
            });
        };
        *self = Budget {
            loops,
            weight: total,
        };
        Ok(count)
    }
}

/// Every compiled loop of `model`, in id order: the names in name order, the
/// copies of one name contiguous, in the order of its parent list and, under
/// one parent, of that parent's copies. Refused when a parent list is empty,
/// repeats or names an unknown loop, when parents form a cycle, and when the
/// copies pass [`MAX_COMPILED_LOOPS`] or [`MAX_COMPILED_WEIGHT`].
pub(super) fn plan_copies(model: &SpecModel) -> Result<Vec<LoopCopy<'_>>, SpecError> {
    let graph = ParentGraph::of(model)?;
    let order = graph.parents_first()?;
    let counts = graph.copy_counts(&order)?;
    Ok(graph.copies(&counts))
}

impl<'m> ParentGraph<'m> {
    fn of(model: &'m SpecModel) -> Result<ParentGraph<'m>, SpecError> {
        let names: Vec<&str> = model.loops.keys().map(String::as_str).collect();
        let index: BTreeMap<&str, usize> = names.iter().enumerate().map(|(i, &n)| (n, i)).collect();
        let parents = (model.loops.iter())
            .map(|(name, def)| parent_indexes(name, def, &index))
            .collect::<Result<_, _>>()?;
        let weights = model.loops.values().map(copy_weight).collect();
        Ok(ParentGraph {
            names,
            parents,
            weights,
        })
    }

    /// Every loop, each after all of its parents; the first parent cycle
    /// found when there is one.
    fn parents_first(&self) -> Result<Vec<usize>, SpecError> {
        let mut order = Vec::with_capacity(self.names.len());
        let mut done = vec![false; self.names.len()];
        for start in 0..self.names.len() {
            if let Some(cycle) = self.walk(start, &mut done, &mut order) {
                let members = cycle.iter().map(|&i| self.names[i].to_string()).collect();
                return Err(SpecError::Cycle { members });
            }
        }
        Ok(order)
    }

    /// A depth-first walk up from `start`, parents in list order, skipping
    /// loops already done: each loop whose parents are all done is done and
    /// joins `order`. The members of a cycle, from the loop the walk reaches
    /// twice, in walk order, when the walk meets one.
    fn walk(&self, start: usize, done: &mut [bool], order: &mut Vec<usize>) -> Option<Vec<usize>> {
        let mut path = vec![(start, 0)];
        while let Some((loop_index, next)) = path.last_mut() {
            let Some(&parent) = self.parents[*loop_index].get(*next) else {
                if !std::mem::replace(&mut done[*loop_index], true) {
                    order.push(*loop_index);
                }
                path.pop();
                continue;
            };
            *next += 1;
            if let Some(repeat) = path.iter().position(|&(seen, _)| seen == parent) {
                return Some(path[repeat..].iter().map(|&(member, _)| member).collect());
            }
            if !done[parent] {
                path.push((parent, 0));
            }
        }
        None
    }

    /// How many copies each loop compiles to: one for a top loop, else the
    /// sum of its parents' copies. `order` puts each loop after its parents.
    /// Refused, before anything is compiled, at the first loop in that order
    /// whose copies take the [`Budget`] past a limit.
    fn copy_counts(&self, order: &[usize]) -> Result<Vec<usize>, SpecError> {
        let mut counts = vec![0; self.names.len()];
        let mut budget = Budget::default();
        for &loop_index in order {
            let parents = &self.parents[loop_index];
            let summed = (parents.iter().map(|&p| counts[p])).try_fold(0, usize::checked_add);
            let count = if parents.is_empty() { Some(1) } else { summed };
            let (name, weight) = (self.names[loop_index], self.weights[loop_index]);
            counts[loop_index] = budget.take(name, count, weight)?;
        }
        Ok(counts)
    }

    /// The copies in id order, once `counts` is within the limit.
    fn copies(&self, counts: &[usize]) -> Vec<LoopCopy<'m>> {
        let firsts: Vec<usize> = (counts.iter())
            .scan(0, |next: &mut usize, &count| {
                let first = *next;
                *next += count;
                Some(first)
            })
            .collect();
        let mut copies = Vec::with_capacity(counts.iter().sum());
        for (&name, parents) in self.names.iter().zip(&self.parents) {
            if parents.is_empty() {
                copies.push(LoopCopy {
                    name,
                    parent: None,
                    under: None,
                });
            }
            for &parent in parents {
                let under = Some(self.names[parent]);
                let ids = (firsts[parent]..firsts[parent] + counts[parent]).map(LoopId);
                copies.extend((ids.map(Some)).map(|parent| LoopCopy {
                    name,
                    parent,
                    under,
                }));
            }
        }
        copies
    }
}

/// What one copy of a loop compiles again: the loop, each of its occurrences
/// and element entries, and each code its trigger, its qualifiers and its
/// element entries list. The counts are lengths of collections the model
/// holds, so their sum fits.
fn copy_weight(def: &LoopModel) -> usize {
    let trigger: usize = def
        .trigger
        .conditions
        .values()
        .map(|codes| codes.texts().len())
        .sum();
    let entry = |entry: &ElementEntryModel| 1 + entry.codes.as_ref().map_or(0, Vec::len);
    let occurrence = |occurrence: &OccurrenceModel| {
        let qualifier = occurrence.qualifier.as_ref().map_or(0, |q| q.codes.len());
        1 + qualifier + occurrence.elements.values().map(entry).sum::<usize>()
    };
    1 + trigger + def.occurrences.values().map(occurrence).sum::<usize>()
}

/// The name indexes of a loop's parents, in the order its `parent` lists
/// them; refused when the list is empty, repeats a name or names an unknown loop.
fn parent_indexes(
    name: &str,
    def: &LoopModel,
    index: &BTreeMap<&str, usize>,
) -> Result<Vec<usize>, SpecError> {
    let Some(parent) = &def.parent else {
        return Ok(Vec::new());
    };
    sorted_once(parent).map_err(|problem| SpecError::BadList {
        loop_name: name.to_string(),
        key: "parent".to_string(),
        problem,
    })?;
    (parent.texts().iter())
        .map(|parent| {
            index
                .get(parent.as_str())
                .copied()
                .ok_or_else(|| SpecError::UnknownParent {
                    loop_name: name.to_string(),
                    parent: parent.clone(),
                })
        })
        .collect()
}
