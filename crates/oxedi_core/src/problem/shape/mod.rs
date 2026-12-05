//! The one shape every problem family has: what kind of problem it is,
//! where it points and what extra a family carries, and a record that holds
//! all of it with the text.
//!
//! The folder holds: this file (the trait, the place, the detail and the
//! record), and one file per family that implements the trait.

use std::fmt;

use crate::diagnostic::{Diagnostic, LoopRef, Rule, SnipLevel};
use crate::spec_load::PackageId;
use crate::write::{EnvelopeSource, ValueOrigin};

/// `impl Problem for $ty` with its kind from the listed variants and its place
/// from `$place`, which reads the problem as `$this`.
macro_rules! problem {
    ($ty:ident $this:ident => $place:expr) => {
        impl Problem for $ty {
            fn kind(&self) -> &'static str {
                stringify!($ty)
            }

            fn place(&self) -> Place<'_> {
                let $this = self;
                $place
            }
        }
    };
    ($ty:ident [$($variant:ident),+ $(,)?] $this:ident => $place:expr) => {
        impl Problem for $ty {
            fn kind(&self) -> &'static str {
                match self {
                    $($ty::$variant { .. } => stringify!($variant),)+
                }
            }

            fn place(&self) -> Place<'_> {
                let $this = self;
                $place
            }
        }
    };
}

mod case;
mod checked;
mod diagnostic;
mod document;
mod finding;
mod kit;
mod mask;
mod refusal;
mod spec;
mod summary;
#[cfg(test)]
mod tests;
mod write_error;

pub(in crate::problem) use diagnostic::file_position;

/// A problem a layer raises: it has a text (`Display`), a kind, a place and,
/// for some families, a detail.
pub trait Problem: fmt::Display {
    /// The variant's name as written in Rust, e.g. `UnknownSegment`. It is a
    /// stable word: callers may match on it, so renaming a variant is a break.
    fn kind(&self) -> &'static str;

    /// The most specific place the problem's fields name.
    fn place(&self) -> Place<'_>;

    /// What the family carries beside the place.
    fn detail(&self) -> Detail<'_> {
        Detail::Plain
    }

    /// The kind, place, text and detail together.
    fn record(&self) -> ProblemRecord<'_> {
        ProblemRecord {
            kind: self.kind(),
            place: self.place(),
            text: self.to_string(),
            detail: self.detail(),
        }
    }
}

/// Where a problem points. Every place borrows from the problem.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place<'a> {
    /// A position in a file.
    File {
        /// The segment, or the end of the stream.
        at: FilePosition,
        /// 1-based element position, when the problem is about one.
        element: Option<usize>,
        /// 1-based component position, when the problem is about one.
        component: Option<usize>,
        /// The open loops, outermost first.
        path: &'a [LoopRef],
    },
    /// An entry of a spec.
    Spec(SpecPlace<'a>),
    /// A cell, a row or a whole table of the tables.
    Cell {
        /// The table.
        table: &'a str,
        /// 0-based row; none for a whole table.
        row: Option<usize>,
        /// The column; none for a whole table or row.
        column: Option<&'a str>,
    },
    /// A field of the envelope.
    Envelope {
        /// The field; `name()` writes it, e.g. `sender_id`.
        field: EnvelopeSource,
    },
    /// A package of a stack.
    Package {
        /// The package's id.
        id: &'a PackageId,
    },
    /// A conformance kit.
    Kit {
        /// The case, when the problem is about one.
        case: Option<&'a str>,
        /// The file, when the problem is about one.
        file: Option<&'a str>,
    },
    /// The problem names no place.
    Nowhere,
}

/// Where in a file a problem points: a segment, or past the last one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilePosition {
    /// The segment at this 0-based index.
    Segment(usize),
    /// The end of the stream, after the last segment.
    EndOfStream,
}

impl FilePosition {
    /// The 0-based segment index, for a column that holds none at the end of
    /// the stream.
    pub fn segment(self) -> Option<usize> {
        match self {
            FilePosition::Segment(index) => Some(index),
            FilePosition::EndOfStream => None,
        }
    }
}

/// An entry of a spec a problem points at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpecPlace<'a> {
    /// The spec as a whole.
    Whole,
    /// A key path from the spec's root.
    Path(&'a str),
    /// A loop, and one of its occurrences when the problem is about one.
    Loop {
        /// The loop's name.
        name: &'a str,
        /// The occurrence's name.
        occurrence: Option<&'a str>,
    },
    /// A table, and one of its columns when the problem is about one.
    Table {
        /// The table's name.
        name: &'a str,
        /// The column's name.
        column: Option<&'a str>,
    },
    /// A segment definition, and one of its elements when the problem is
    /// about one.
    Segment {
        /// The segment id.
        id: &'a str,
        /// The element's position as the spec writes it.
        position: Option<&'a str>,
    },
    /// A balancing rule.
    Balance {
        /// The rule's name.
        rule: &'a str,
    },
    /// A summary.
    Summary {
        /// The summary's name.
        name: &'a str,
    },
}

/// What a family carries beside the kind and the place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Detail<'a> {
    /// A reading diagnostic.
    Diagnostic {
        /// The SNIP level.
        level: SnipLevel,
        /// The rule that failed.
        rule: &'a Rule,
        /// The offending value as it appears in the file.
        datum: &'a [u8],
        /// Who reported it.
        origin: &'a str,
        /// The external validator's own code, when it has one.
        code: Option<&'a str>,
    },
    /// A write finding.
    Finding {
        /// Where the value comes from, when the finding is about a value.
        origin: Option<&'a ValueOrigin>,
        /// The diagnostic of reading the written file back, for a read-back finding.
        diagnostic: Option<&'a Diagnostic>,
    },
    /// Nothing more.
    Plain,
}

/// A problem as data: its kind, place, text and detail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProblemRecord<'a> {
    /// The variant's name.
    pub kind: &'static str,
    /// Where it points.
    pub place: Place<'a>,
    /// Its text.
    pub text: String,
    /// What its family carries.
    pub detail: Detail<'a>,
}
