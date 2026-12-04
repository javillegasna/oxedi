//! The shape of a reading diagnostic.

use super::{Detail, FilePosition, Place, Problem};
use crate::diagnostic::Diagnostic;

/// The diagnostic's position in the file: its segment, or the end of the
/// stream when it names none.
pub(in crate::problem) fn file_position(diagnostic: &Diagnostic) -> FilePosition {
    diagnostic
        .segment
        .map_or(FilePosition::EndOfStream, FilePosition::Segment)
}

impl Problem for Diagnostic {
    fn kind(&self) -> &'static str {
        self.rule.kind()
    }

    fn place(&self) -> Place<'_> {
        Place::File {
            at: file_position(self),
            element: self.element,
            component: self.component,
            path: &self.path,
        }
    }

    fn detail(&self) -> Detail<'_> {
        Detail::Diagnostic {
            level: self.level,
            rule: &self.rule,
            datum: &self.datum,
            origin: self.origin(),
            code: self.code(),
        }
    }
}
