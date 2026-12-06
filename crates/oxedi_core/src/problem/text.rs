//! The pieces the texts of the problems are written from: a count and its
//! noun (`Counted`), a trigger's conditions (`Conditions`, and with its
//! choices `TriggerConditions`), a list of names
//! (`render_names`), the phrases of a delimiter's role and a header place
//! (`role_phrase`, `place_phrase`), the longest code list a text spells out
//! (`MAX_LISTED_CODES`), element positions as X12 names (`Elements`), a
//! syntax rule as a spec writes it (`RuleName`), and a row named by its
//! position (`RowIndex`) or by its `row` value (`RowValue`).

use std::fmt;

use crate::delimiters::{DelimiterRole, HeaderPlace};
use crate::message::ElementRef;
use crate::spec::{ROW_COLUMN, SyntaxKind, Trigger};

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

/// A row named by its 0-based position in its table: `row index 3`. The
/// value of a table's `row` column, a 1-based ordinal, is a [`RowValue`].
pub(crate) struct RowIndex(pub(crate) usize);

impl fmt::Display for RowIndex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "row index {}", self.0)
    }
}

/// A value of a table's `row` column, as the column it comes from: `"row" 4`.
pub(crate) struct RowValue(pub(crate) i64);

impl fmt::Display for RowValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{ROW_COLUMN:?} {}", self.0)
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
        let values = self
            .0
            .iter()
            .map(|(position, value)| (*position, Written::One(value.as_ref())));
        write_where(f, values)
    }
}

/// A trigger's conditions and choices merged in position order, as
/// [`Conditions`] writes them, a choice as its list:
/// ` where {1: ["DN", "P3"], 3: "X"}`.
pub(crate) struct TriggerConditions<'a>(pub(crate) &'a Trigger);

impl fmt::Display for TriggerConditions<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let conditions =
            (self.0.conditions.iter()).map(|(position, value)| (*position, Written::One(value)));
        let choices =
            (self.0.choices.iter()).map(|(position, codes)| (*position, Written::Listed(codes)));
        let mut values: Vec<_> = conditions.chain(choices).collect();
        values.sort_by_key(|(position, _)| *position);
        write_where(f, values.into_iter())
    }
}

/// One value a trigger tests at a position: a code, or a list of codes.
enum Written<'a> {
    One(&'a [u8]),
    Listed(&'a [String]),
}

impl fmt::Display for Written<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Written::One(value) => write!(f, "{:?}", String::from_utf8_lossy(value)),
            Written::Listed(codes) => write!(f, "[{}]", render_names(codes)),
        }
    }
}

// ` where {<position>: <value>, ...}`, or nothing for no values.
fn write_where<'a>(
    f: &mut fmt::Formatter<'_>,
    mut values: impl Iterator<Item = (usize, Written<'a>)>,
) -> fmt::Result {
    let Some((position, value)) = values.next() else {
        return Ok(());
    };
    write!(f, " where {{{position}: {value}")?;
    values.try_for_each(|(position, value)| write!(f, ", {position}: {value}"))?;
    f.write_str("}")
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
