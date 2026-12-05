//! The text of a segment's hierarchy that was rejected.

use std::fmt;

use crate::spec_load::{HierarchyError, HierarchyRole};

impl fmt::Display for HierarchyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HierarchyError::UndefinedElement { role, position } => write!(
                f,
                "{} names element {position}, which the segment does not define: name one of \
                 its elements",
                role_text(*role)
            ),
            HierarchyError::CompositeElement { role, position } => write!(
                f,
                "{} names element {position}, which is a composite: a hierarchical level's id \
                 and parent pointer are each one number, so name a simple element",
                role_text(*role)
            ),
            HierarchyError::SamePosition { position } => write!(
                f,
                "the id and the parent pointer are both element {position}: name two different \
                 elements"
            ),
        }
    }
}

/// The element a role names, as the sentence's subject.
fn role_text(role: HierarchyRole) -> &'static str {
    match role {
        HierarchyRole::Id => "its id",
        HierarchyRole::Parent => "its parent pointer",
    }
}
