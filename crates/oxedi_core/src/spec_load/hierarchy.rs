//! A segment's hierarchy: the element that holds a hierarchical level's id
//! and the one that holds its parent's, checked against the elements the
//! segment defines.

use std::collections::BTreeMap;

use super::error::SpecError;
use super::model::HierarchyModel;
use crate::spec::Hierarchy;

/// Which of a hierarchy's two elements an error is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HierarchyRole {
    /// The element that holds the level's id.
    Id,
    /// The element that holds the id of the level it sits under.
    Parent,
}

/// Why a segment's hierarchy was rejected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HierarchyError {
    /// The id or the parent pointer names a position the segment does not
    /// define.
    UndefinedElement {
        /// The element the error is about.
        role: HierarchyRole,
        /// The 1-based position as written.
        position: usize,
    },
    /// The id and the parent pointer name the same element.
    SamePosition {
        /// The 1-based position both name.
        position: usize,
    },
}

impl std::error::Error for HierarchyError {}

/// Compiles the hierarchy of `segment`: the id first, then the parent, must
/// each name an element of `elements` (compiled or as the model holds them),
/// and the two must differ.
pub(super) fn compile_hierarchy<E>(
    segment: &str,
    model: &HierarchyModel,
    elements: &BTreeMap<usize, E>,
) -> Result<Hierarchy, SpecError> {
    check(model, elements).map_err(|reason| SpecError::BadHierarchy {
        segment: segment.to_string(),
        reason,
    })
}

fn check<E>(
    model: &HierarchyModel,
    elements: &BTreeMap<usize, E>,
) -> Result<Hierarchy, HierarchyError> {
    let named = [
        (HierarchyRole::Id, model.id),
        (HierarchyRole::Parent, model.parent),
    ];
    if let Some(&(role, position)) = named.iter().find(|(_, at)| !elements.contains_key(at)) {
        return Err(HierarchyError::UndefinedElement { role, position });
    }
    if model.id == model.parent {
        return Err(HierarchyError::SamePosition { position: model.id });
    }
    Ok(Hierarchy {
        id: model.id,
        parent: model.parent,
    })
}
