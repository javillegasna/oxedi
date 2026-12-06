//! The pieces the rule messages are written from: the
//! segment that opened a loop, lists cut at a limit, counts and amounts, and
//! who reported an external finding. Each is a small value with its own
//! `Display`, so a message is one `write!` over them.

use std::fmt;

use crate::diagnostic::{LoopPath, LoopRef, ParentFault, ParentLevel};
use crate::message::{ElementRef, Quoted, render_key};
use crate::problem::FilePosition;
use crate::problem::text::{Elements, MAX_LISTED_CODES, RuleName};
use crate::spec::SyntaxKind;
use crate::value::decimal_display;

/// The most segment indexes a balancing message spells out; a longer list
/// ends with the count of the rest.
pub(super) const MAX_LISTED_SEGMENTS: usize = 10;

/// The segment that opened a loop, before the rest of the sentence:
/// `opened at segment #2 `, or nothing when the loop opened implicitly.
pub(super) struct OpenedAt(pub(super) Option<usize>);

impl fmt::Display for OpenedAt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            Some(index) => write!(f, "opened at segment #{index} "),
            None => Ok(()),
        }
    }
}

/// The segment that opened a loop, at the end of a sentence:
/// ` of segment #2`, or nothing when the loop opened implicitly.
pub(super) struct OfSegment(pub(super) Option<usize>);

impl fmt::Display for OfSegment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            Some(index) => write!(f, " of segment #{index}"),
            None => Ok(()),
        }
    }
}

/// How a loop opened: `opened at segment #2` or `opened implicitly`.
pub(super) struct Opener(pub(super) Option<usize>);

impl fmt::Display for Opener {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            Some(index) => write!(f, "opened at segment #{index}"),
            None => write!(f, "opened implicitly"),
        }
    }
}

/// The first `limit` items, separated by commas, then ` and N more` for the
/// items past the limit.
pub(super) struct Cut<'a, T> {
    pub(super) items: &'a [T],
    pub(super) limit: usize,
    pub(super) item: fn(&T, &mut fmt::Formatter<'_>) -> fmt::Result,
}

impl<T> fmt::Display for Cut<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, item) in self.items.iter().take(self.limit).enumerate() {
            if i > 0 {
                f.write_str(", ")?;
            }
            (self.item)(item, f)?;
        }
        match self.items.len().saturating_sub(self.limit) {
            0 => Ok(()),
            rest => write!(f, " and {rest} more"),
        }
    }
}

/// A short list in parentheses after a space, ` ("A", "B")`; a list longer
/// than [`MAX_LISTED_CODES`] is left out, as its count already says enough.
pub(super) struct ShortList<'a> {
    pub(super) items: &'a [String],
    pub(super) item: fn(&String, &mut fmt::Formatter<'_>) -> fmt::Result,
}

impl fmt::Display for ShortList<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.items.len() > MAX_LISTED_CODES {
            return Ok(());
        }
        let all = Cut {
            items: self.items,
            limit: MAX_LISTED_CODES,
            item: self.item,
        };
        write!(f, " ({all})")
    }
}

/// A code as the file would hold it, quoted and escaped.
pub(super) fn quoted_code(code: &String, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "{}", Quoted(code.as_bytes()))
}

/// A name from the spec, as a Rust string literal.
pub(super) fn debug_name(name: &String, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "{name:?}")
}

/// A segment index, `#7`.
pub(super) fn segment_index(index: &usize, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "#{index}")
}

/// How many codes a list holds: `the one code` or `one of the 3 codes`.
pub(super) struct CodeCount(pub(super) usize);

impl fmt::Display for CodeCount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            1 => write!(f, "the one code"),
            count => write!(f, "one of the {count} codes"),
        }
    }
}

/// The occurrence whose own code list, requirement or lengths apply,
/// ` in occurrence "name"`, or nothing for the element's definition.
pub(super) struct InOccurrence<'a>(pub(super) Option<&'a String>);

impl fmt::Display for InOccurrence<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            Some(occurrence) => write!(f, " in occurrence {occurrence:?}"),
            None => Ok(()),
        }
    }
}

/// What refused a dropped row: `column "child_loop" refused its value`, or
/// the row's values as a whole when no one column did.
pub(super) struct RefusedBy<'a>(pub(super) Option<&'a String>);

impl fmt::Display for RefusedBy<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            Some(column) => write!(f, "column {column:?} refused its value"),
            None => write!(f, "its values do not match the table's columns"),
        }
    }
}

/// Where a count of loop instances is taken: under one instance of the
/// parent loop, or at the root.
pub(super) struct Parent<'a>(pub(super) Option<&'a String>);

impl fmt::Display for Parent<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            Some(parent) => write!(f, "under one instance of loop {parent:?}"),
            None => write!(f, "at the root"),
        }
    }
}

/// How far a balance is off, ` (off by 312.50)`, or nothing when the
/// difference does not fit an `i128`.
pub(super) struct OffBy {
    pub(super) expected: i128,
    pub(super) computed: i128,
    pub(super) scale: u8,
}

impl fmt::Display for OffBy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.expected.checked_sub(self.computed) {
            Some(difference) => write!(f, " (off by {})", decimal_display(difference, self.scale)),
            None => Ok(()),
        }
    }
}

/// Who reported an external finding: `(reported by pyx12, code E1)`, or
/// without the code when there is none.
pub(super) struct Reporter<'a> {
    pub(super) origin: &'a str,
    pub(super) code: Option<&'a str>,
}

impl fmt::Display for Reporter<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.code {
            Some(code) => write!(f, "(reported by {}, code {code})", self.origin),
            None => write!(f, "(reported by {})", self.origin),
        }
    }
}

/// Where a diagnostic points in the stream: `segment #3`, then the element
/// when known, and its component when both are known; `end of stream` names no
/// segment. A component alone writes no position.
pub(super) struct Location {
    pub(super) at: FilePosition,
    pub(super) element: Option<usize>,
    pub(super) component: Option<usize>,
}

impl fmt::Display for Location {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.at {
            FilePosition::Segment(segment) => write!(f, "segment #{segment}")?,
            FilePosition::EndOfStream => write!(f, "end of stream")?,
        }
        match (self.element, self.component) {
            (Some(element), Some(component)) => {
                write!(f, ", element {element}, component {component}")
            }
            (Some(element), None) => write!(f, ", element {element}"),
            (None, _) => Ok(()),
        }
    }
}

/// The open loops a diagnostic sits in: `the root` when none is open.
pub(super) struct Within<'a>(pub(super) &'a [LoopRef]);

impl fmt::Display for Within<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.0.is_empty() {
            f.write_str("the root")
        } else {
            write!(f, "{}", LoopPath(self.0))
        }
    }
}

/// The sentence of a broken syntax rule: the rule as its letter and positions
/// (`P0304`), then what it requires and which elements are at fault.
pub(super) struct SyntaxSentence<'a> {
    pub(super) segment_id: &'a [u8],
    pub(super) kind: SyntaxKind,
    pub(super) positions: &'a [usize],
    pub(super) at_fault: &'a [usize],
}

impl SyntaxSentence<'_> {
    fn elements<'b>(&'b self, positions: &'b [usize]) -> Elements<'b> {
        Elements {
            segment_id: self.segment_id,
            positions,
        }
    }

    /// The condition of a `C` or `L` rule and the positions it governs.
    fn condition(&self) -> (&[usize], &[usize]) {
        (
            self.positions.get(..1).unwrap_or_default(),
            self.positions.get(1..).unwrap_or_default(),
        )
    }

    /// What the rule requires and which elements are at fault.
    fn requirement(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            SyntaxKind::Paired => self.paired(f),
            SyntaxKind::Required => write!(
                f,
                "at least one of {} must be present",
                self.elements(self.positions)
            ),
            SyntaxKind::Exclusion => self.exclusion(f),
            SyntaxKind::Conditional => self.conditional(f),
            SyntaxKind::ListConditional => self.list_conditional(f),
        }
    }

    fn paired(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let fault = self.elements(self.at_fault);
        write!(
            f,
            "{} go together, and {fault} {} missing or empty",
            self.elements(self.positions),
            fault.verb()
        )
    }

    fn exclusion(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "only one of {} may be present, and ",
            self.elements(self.positions)
        )?;
        match self.positions.len() {
            2 => write!(f, "both are"),
            _ => write!(f, "{} are present", self.elements(self.at_fault)),
        }
    }

    fn conditional(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (first, rest) = self.condition();
        write!(
            f,
            "{} is present, so {} must be, and ",
            self.elements(first),
            self.elements(rest)
        )?;
        let fault = self.elements(self.at_fault);
        match (self.at_fault.len() == rest.len(), rest.len()) {
            (true, 1) => write!(f, "it is missing or empty"),
            (true, _) => write!(f, "they are missing or empty"),
            (false, _) => write!(f, "{fault} {} missing or empty", fault.verb()),
        }
    }

    fn list_conditional(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (first, rest) = self.condition();
        write!(
            f,
            "{} is present, so at least one of {} must be",
            self.elements(first),
            self.elements(rest)
        )
    }
}

impl fmt::Display for SyntaxSentence<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "syntax rule {} of {} is broken: ",
            RuleName {
                kind: self.kind,
                positions: self.positions
            },
            String::from_utf8_lossy(self.segment_id)
        )?;
        self.requirement(f)
    }
}

/// The hierarchical level the file's order nests another one under, by its
/// loop and ordinal as a loop path writes them: `loop 2000B#2 opened at
/// segment #12`.
pub(super) struct Enclosing<'a>(pub(super) &'a ParentLevel);

impl fmt::Display for Enclosing<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let ParentLevel {
            loop_name,
            ordinal,
            opened_at,
        } = self.0;
        let name = render_key(loop_name);
        write!(f, "loop {name}#{ordinal} opened at segment #{opened_at}")
    }
}

/// The sentence of a parent pointer that disagrees with the file's nesting:
/// the pointer's element, how it disagrees, and what to write instead. The
/// pointer as written is left to the datum, so a mask rewrites it.
pub(super) struct ParentSentence<'a> {
    pub(super) segment_id: &'a [u8],
    pub(super) element: usize,
    pub(super) fault: &'a ParentFault,
}

impl fmt::Display for ParentSentence<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let pointer = ElementRef::simple(self.segment_id, self.element);
        write!(f, "{pointer} ")?;
        match self.fault {
            ParentFault::OnTopLevel => write!(
                f,
                "points to a parent, but this hierarchical level is a top level: no level encloses it; leave {pointer} empty"
            ),
            ParentFault::NoEarlierLevel { under } => write!(
                f,
                "names no earlier hierarchical level; the file's order nests this level under {}: write that level's id",
                Enclosing(under)
            ),
            ParentFault::NotEnclosing { under } => write!(
                f,
                "names an earlier hierarchical level, but not the one that encloses this level; the file's order nests it under {}: write that level's id, or move the level under the one it names",
                Enclosing(under)
            ),
        }
    }
}
