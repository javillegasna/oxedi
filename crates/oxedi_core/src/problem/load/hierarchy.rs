//! The text of a segment's hierarchy that was rejected.

use std::fmt;

use crate::spec_load::{HierarchyError, HierarchyRole};

impl fmt::Display for HierarchyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HierarchyError::UndefinedElement { role, position } => write!(
                f,
                "its {} names element {position}, which the segment does not define: name one of \
                 its elements",
                role_text(*role)
            ),
            HierarchyError::CompositeElement { role, position } => write!(
                f,
                "its {} names element {position}, which is a composite: a hierarchical level's \
                 id, parent pointer and child code are each one value, so name a simple element",
                role_text(*role)
            ),
            HierarchyError::SamePosition {
                roles: [first, second],
                position,
            } => write!(
                f,
                "the {} and the {} are both element {position}: name two different elements",
                role_text(*first),
                role_text(*second)
            ),
        }
    }
}

/// What the element a role names holds.
fn role_text(role: HierarchyRole) -> &'static str {
    match role {
        HierarchyRole::Id => "id",
        HierarchyRole::Parent => "parent pointer",
        HierarchyRole::ChildCode => "child code",
    }
}
