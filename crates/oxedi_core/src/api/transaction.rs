//! The rule that refuses a file of another transaction set than a spec
//! reads, written once and fed segments by its two readers: an indexed
//! document and the segments a stream has yet to read.

use super::batches::innermost_envelope;
use crate::document::Document;
use crate::element::Element;
use crate::segment::Segment;
use crate::spec::{DeclaredVersion, OtherTransaction, Spec};
use crate::spec_load::Builtin;
use crate::tokenizer::Tokenizer;

/// What a spec tells its own files by: where a file declares its version,
/// and the transaction header with the codes its elements are restricted to.
struct TransactionRule<'s> {
    version: &'s DeclaredVersion,
    /// The id of the trigger of the innermost envelope loop.
    header: &'s [u8],
    /// The 1-based positions of the header's elements restricted to codes,
    /// each with its codes; never empty.
    coded: Vec<(usize, &'s [String])>,
}

/// What the segments read so far say about a file.
#[derive(Default)]
struct Marks {
    /// Whether the first segment the declaration names holds a version the
    /// spec covers; `None` until that segment is read.
    declared: Option<bool>,
    /// Whether a transaction header was read.
    headed: bool,
    /// The first header code outside the spec's.
    refused: Option<OtherTransaction>,
}

impl Marks {
    /// `true` once no later segment can change the answer.
    fn settled(&self) -> bool {
        match self.declared {
            Some(true) => self.headed,
            Some(false) => self.refused.is_some(),
            None => false,
        }
    }
}

impl<'s> TransactionRule<'s> {
    /// The rule of `spec`; `None` for a spec that refuses nothing: one that
    /// declares no version, has no envelope loop or restricts no element of
    /// its transaction header to codes.
    fn of(spec: &'s Spec) -> Option<Self> {
        let version = spec.version()?;
        let header = spec
            .get(innermost_envelope(spec)?)
            .trigger
            .segment
            .as_slice();
        let elements = spec.segment(header)?.elements.iter();
        let coded: Vec<(usize, &[String])> = elements
            .filter(|(_, def)| !def.codes.is_empty())
            .map(|(&at, def)| (at, def.codes.as_slice()))
            .collect();
        (!coded.is_empty()).then_some(Self {
            version,
            header,
            coded,
        })
    }

    /// `true` for the id of a segment the rule reads: the one the declaration
    /// names or a transaction header. A reader may leave the others unparsed.
    fn reads(&self, id: &[u8]) -> bool {
        id == self.version.segment.as_slice() || id == self.header
    }

    /// The refusal of a file, unless it declares a version the spec covers
    /// that is of no other built-in's transaction set than the spec's.
    fn verdict(&self, marks: Marks) -> Result<(), OtherTransaction> {
        let Some(refused) = marks.refused else {
            return Ok(());
        };
        let version_shared =
            marks.declared == Some(true) && Builtin::declares(&refused.found, self.version);
        if marks.declared == Some(true) && !version_shared {
            return Ok(());
        }
        Err(OtherTransaction {
            version_shared,
            ..refused
        })
    }

    /// The answer for a file whose `segments` come in file order, stopping
    /// at the first segment that settles it: the first header after the
    /// declaration when that holds a version the spec covers, else the first
    /// refused one.
    fn check<'a>(
        &self,
        segments: impl IntoIterator<Item = Segment<'a>>,
    ) -> Result<(), OtherTransaction> {
        let mut marks = Marks::default();
        for segment in segments {
            marks.declared = marks.declared.or_else(|| self.version.matches(&segment));
            marks.headed |= segment.id == self.header;
            marks.refused = marks.refused.or_else(|| self.refusal(&segment));
            if marks.settled() {
                break;
            }
        }
        self.verdict(marks)
    }

    // The first element of `segment`, when it is a header, that holds a code
    // outside the spec's; an empty or absent element is left to the element
    // checks.
    fn refusal(&self, segment: &Segment<'_>) -> Option<OtherTransaction> {
        if segment.id != self.header {
            return None;
        }
        self.coded.iter().find_map(|&(position, codes)| {
            let Some(Element::Simple(value)) = segment.element(position) else {
                return None;
            };
            let value: &[u8] = value.as_ref();
            let known = codes.iter().any(|code| code.as_bytes() == value);
            (!value.is_empty() && !known).then(|| self.other(segment, position, value, codes))
        })
    }

    // The refusal of the header `segment` for the `value` its element at
    // `position` holds, outside `codes`.
    fn other(
        &self,
        segment: &Segment<'_>,
        position: usize,
        value: &[u8],
        codes: &[String],
    ) -> OtherTransaction {
        let lossy = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
        OtherTransaction {
            segment: segment.index,
            at: format!("{}{position:02}", lossy(segment.id)),
            found: lossy(value),
            codes: codes.into(),
            version_at: format!(
                "{}{:02}",
                lossy(&self.version.segment),
                self.version.element
            ),
            versions: self.version.values.iter().map(|v| lossy(v)).collect(),
            version_shared: false,
        }
    }
}

/// Refuses `document` as another transaction set or guide than `spec` reads
/// when both of the file's marks disagree with the spec: it does not declare
/// a version the spec covers (the first segment the declaration names, as
/// the choice of a spec reads it), and a transaction header (the trigger of
/// the innermost envelope loop) holds, at an element `spec` restricts to
/// codes, a non-empty code outside them. A file that declares the spec's
/// version is read, a wrong header code then being an element diagnostic,
/// unless that code is the transaction set of a built-in that declares the
/// same version: the 270 and the 271 of 4010 do. A spec that declares no version, or restricts no element of its header,
/// refuses nothing. Only the declaration and the headers are parsed.
pub fn check_transaction(spec: &Spec, document: &Document<'_>) -> Result<(), OtherTransaction> {
    let Some(rule) = TransactionRule::of(spec) else {
        return Ok(());
    };
    let read = (0..document.len())
        .filter(|&index| document.segment_id(index).is_some_and(|id| rule.reads(id)))
        .filter_map(|index| document.segment(index));
    rule.check(read)
}

/// [`check_transaction`] over the segments `segments` has yet to give,
/// without an index: it reads a copy of the reader, parsing only the
/// declaration and the headers, and stops where the answer is settled.
pub(super) fn check_segments(
    spec: &Spec,
    segments: &Tokenizer<'_>,
) -> Result<(), OtherTransaction> {
    let Some(rule) = TransactionRule::of(spec) else {
        return Ok(());
    };
    let mut segments = segments.clone();
    rule.check(std::iter::from_fn(|| {
        segments.next_with_id(|id| rule.reads(id))
    }))
}
