//! The text of a block that was rejected.

use std::fmt;

use crate::spec_load::BlockError;

impl fmt::Display for BlockError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BlockError::NoForms => {
                f.write_str("it has no forms: give at least one segment under \"forms\"")
            }
            BlockError::EmptyName { key } => write!(f, "{key} has an empty name: give it a name"),
            BlockError::UndefinedSegment { key, segment } => write!(
                f,
                "{key} names segment \"{segment}\", which the spec does not define: define it \
                 under \"segments\" or remove it"
            ),
            BlockError::UndefinedElement { key, place } => write!(
                f,
                "{key} names {place}, which segment \"{}\" does not define: name one of its \
                 elements",
                String::from_utf8_lossy(place.segment_id())
            ),
            BlockError::CompositeElement { key, place } => write!(
                f,
                "{key} names {place}, which is a composite: name one of its components, as \
                 \"{}-1\"",
                place.element()
            ),
        }
    }
}
