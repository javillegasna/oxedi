//! A segment's hierarchy: the element that holds a hierarchical level's id
//! and the one that holds its parent's, checked against the elements the
//! segment defines. Both are read as simple values, so neither may name a
//! composite element.

use std::collections::BTreeMap;

use super::error::SpecError;
use super::model::{ElementModel, HierarchyModel};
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
    /// The id or the parent pointer names a composite element, whose value
    /// is not one number.
    CompositeElement {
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
/// each name a simple element of `elements`, as the model holds them, and
/// the two must differ.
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
    let named = [
        (HierarchyRole::Id, model.id),
        (HierarchyRole::Parent, model.parent),
    ];
    named
        .into_iter()
        .try_for_each(|(role, position)| match elements.get(&position) {
            None => Err(HierarchyError::UndefinedElement { role, position }),
            Some(element) if !element.composite.is_empty() => {
                Err(HierarchyError::CompositeElement { role, position })
            }
            Some(_) => Ok(()),
        })?;
    if model.id == model.parent {
        return Err(HierarchyError::SamePosition { position: model.id });
    }
    Ok(Hierarchy {
        id: model.id,
        parent: model.parent,
    })
}
