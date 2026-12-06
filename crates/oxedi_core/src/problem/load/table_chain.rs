//! The declared occurrences a table error's message quotes.

use std::fmt;

use crate::problem::text::render_names;

/// The occurrences a loop declares, or that it declares none.
pub(super) struct Declared<'a>(pub(super) &'a [String]);

impl fmt::Display for Declared<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.0.is_empty() {
            return f.write_str("it declares none");
        }
        write!(f, "it declares {}", render_names(self.0))
    }
}
