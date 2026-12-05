//! The pieces the texts of the problems are written from: a count and its
//! noun (`Counted`), a trigger's conditions (`Conditions`), a list of names
//! (`render_names`), the phrases of a delimiter's role and a header place
//! (`role_phrase`, `place_phrase`), the longest code list a text spells out
//! (`MAX_LISTED_CODES`), element positions as X12 names (`Elements`) and a
//! syntax rule as a spec writes it (`RuleName`).

use std::fmt;

use crate::delimiters::{DelimiterRole, HeaderPlace};
use crate::message::ElementRef;
use crate::spec::SyntaxKind;

/// What a delimiter is called in a message, by its role.
pub(crate) const fn role_phrase(role: DelimiterRole) -> &'static str {
    match role {
        DelimiterRole::Element => "element separator",
        DelimiterRole::Component => "component separator",
        DelimiterRole::Segment => "segment terminator",
        DelimiterRole::Repetition => "repetition separator",
        DelimiterRole::Release => "release character",
    }
}

/// What a place of the interchange header holds, as a message names it.
pub(crate) const fn place_phrase(place: HeaderPlace) -> &'static str {
    match place {
        HeaderPlace::Delimiter(role) => role_phrase(role),
        HeaderPlace::Version => "interchange version",
    }
}

/// The longest code list a message spells out; a longer list gives its count.
pub(crate) const MAX_LISTED_CODES: usize = 5;

/// A count and its noun, in the singular for one and the plural otherwise.
pub(crate) struct Counted(
    pub(crate) usize,
    pub(crate) &'static str,
    pub(crate) &'static str,
);

impl fmt::Display for Counted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let noun = if self.0 == 1 { self.1 } else { self.2 };
        write!(f, "{} {noun}", self.0)
    }
}

/// The conditions of a trigger as ` where {1: "PR", 2: "X"}` (with the
/// leading space), or nothing when there are none. Values are read lossily.
pub(crate) struct Conditions<'a, V>(pub(crate) &'a [(usize, V)]);

impl<V: AsRef<[u8]>> fmt::Display for Conditions<'_, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.0.is_empty() {
            return Ok(());
        }
        f.write_str(" where {")?;
        for (index, (position, value)) in self.0.iter().enumerate() {
            if index > 0 {
                f.write_str(", ")?;
            }
            write!(
                f,
                "{position}: {:?}",
                String::from_utf8_lossy(value.as_ref())
            )?;
        }
        f.write_str("}")
    }
}

/// Names quoted and joined with commas.
pub(crate) fn render_names<S: AsRef<str>>(names: &[S]) -> String {
    names
        .iter()
        .map(|name| format!("{:?}", name.as_ref()))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Element positions of one segment as X12 names, joined for a sentence:
/// `N103`, `N103 and N104`, `N103, N104 and N105`.
pub(crate) struct Elements<'a> {
    pub(crate) segment_id: &'a [u8],
    pub(crate) positions: &'a [usize],
}

impl fmt::Display for Elements<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = |position: usize| ElementRef::simple(self.segment_id, position);
        let Some((last, init)) = self.positions.split_last() else {
            return Ok(());
        };
        for (i, &position) in init.iter().enumerate() {
            let separator = if i == 0 { "" } else { ", " };
            write!(f, "{separator}{}", name(position))?;
        }
        let separator = if init.is_empty() { "" } else { " and " };
        write!(f, "{separator}{}", name(*last))
    }
}

impl Elements<'_> {
    /// `is` for one element, `are` for any other count.
    pub(crate) fn verb(&self) -> &'static str {
        if self.positions.len() == 1 {
            "is"
        } else {
            "are"
        }
    }
}

/// A syntax rule as a spec writes it: its letter, then each position as two
/// digits, `P0304`.
pub(crate) struct RuleName<'a> {
    pub(crate) kind: SyntaxKind,
    pub(crate) positions: &'a [usize],
}

impl fmt::Display for RuleName<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.kind.letter())?;
        self.positions
            .iter()
            .try_for_each(|position| write!(f, "{position:02}"))
    }
}
