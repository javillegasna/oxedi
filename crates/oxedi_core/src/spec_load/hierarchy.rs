//! A segment's hierarchy: the elements that hold a hierarchical level's id,
//! its parent's and, when it has one, its child code, checked against the
//! elements the segment defines. Each is one simple value, so none may name
//! a composite element.

use std::collections::BTreeMap;

use super::error::SpecError;
use super::model::{ElementModel, HierarchyModel};
use crate::spec::Hierarchy;

/// Which of a hierarchy's elements an error is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HierarchyRole {
    /// The element that holds the level's id.
    Id,
    /// The element that holds the id of the level it sits under.
    Parent,
    /// The element that says whether levels sit under it.
    ChildCode,
}

/// Why a segment's hierarchy was rejected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HierarchyError {
    /// One of them names a position the segment does not define.
    UndefinedElement {
        /// The element the error is about.
        role: HierarchyRole,
        /// The 1-based position as written.
        position: usize,
    },
    /// One of them names a composite element, which holds several values.
    CompositeElement {
        /// The element the error is about.
        role: HierarchyRole,
        /// The 1-based position as written.
        position: usize,
    },
    /// Two of them name the same element.
    SamePosition {
        /// The two, in the order id, parent pointer, child code.
        roles: [HierarchyRole; 2],
        /// The 1-based position both name.
        position: usize,
    },
}

impl std::error::Error for HierarchyError {}

/// Compiles the hierarchy of `segment`: the id first, then the parent, then
/// the child code must each name a simple element of `elements`, as the model
/// holds them, and no two the same.
pub(super) fn compile_hierarchy(
    segment: &str,
    model: &HierarchyModel,
    elements: &BTreeMap<usize, ElementModel>,
) -> Result<Hierarchy, SpecError> {
    check(model, elements).map_err(|reason| SpecError::BadHierarchy {
        segment: segment.to_string(),
        reason,
    })
}

fn check(
    model: &HierarchyModel,
    elements: &BTreeMap<usize, ElementModel>,
) -> Result<Hierarchy, HierarchyError> {
    let child_code = model.child_code.map(|at| (HierarchyRole::ChildCode, at));
    let named: Vec<(HierarchyRole, usize)> = [
        (HierarchyRole::Id, model.id),
        (HierarchyRole::Parent, model.parent),
    ]
    .into_iter()
    .chain(child_code)
    .collect();
    named
        .iter()
        .try_for_each(|&(role, position)| match elements.get(&position) {
            None => Err(HierarchyError::UndefinedElement { role, position }),
            Some(element) if !element.composite.is_empty() => {
                Err(HierarchyError::CompositeElement { role, position })
            }
            Some(_) => Ok(()),
        })?;
    if let Some((roles, position)) = shared(&named) {
        return Err(HierarchyError::SamePosition { roles, position });
    }
    Ok(Hierarchy {
        id: model.id,
        parent: model.parent,
        child_code: model.child_code,
    })
}

/// The first two of `named` at one position, with it.
fn shared(named: &[(HierarchyRole, usize)]) -> Option<([HierarchyRole; 2], usize)> {
    named
        .iter()
        .enumerate()
        .find_map(|(at, &(second, position))| {
            let mut before = named.iter().take(at);
            let &(first, _) = before.find(|(_, other)| *other == position)?;
            Some(([first, second], position))
        })
}
