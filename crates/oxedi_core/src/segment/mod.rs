//! A generic segment, borrowed from the input buffer.
//!
//! A segment is an id plus elements. It carries its own `raw` bytes and its
//! position in the stream so that every later layer can point back at the
//! exact input it came from.

use crate::delimiters::Delimiters;
use crate::element::{Element, Pieces};
use crate::frame::Frame;

mod serializer;

pub(crate) use serializer::{SegmentOutput, SegmentSerializer, Trailing};

/// One segment of the input. Everything borrows from the buffer except
/// values that needed unescaping (see [`Element`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Segment<'a> {
    /// 0-based position in the token stream.
    pub index: usize,
    /// Exact bytes this segment accounts for: leading trivia, body, terminator.
    pub raw: &'a [u8],
    /// Segment identifier (`ISA`, `CLP`, …). Empty for an empty or trivia-only frame.
    pub id: &'a [u8],
    /// Elements after the identifier, in X12 order: `elements[0]` is `XX01`.
    pub elements: Vec<Element<'a>>,
    /// `false` only when the input ended before this segment's terminator.
    pub terminated: bool,
}

impl<'a> Segment<'a> {
    /// Parses a frame's body into id and elements.
    pub fn parse(index: usize, frame: Frame<'a>, delims: &Delimiters) -> Self {
        let mut segment = Segment::empty();
        segment.reparse(index, frame, delims);
        segment
    }

    /// The id of the segment whose body is `body`, as [`Segment::id`] holds
    /// it, without parsing its elements.
    pub(crate) fn id_of(body: &'a [u8], delims: &Delimiters) -> &'a [u8] {
        let mut pieces = Pieces::new(body, delims.element, delims.release);
        pieces.next().unwrap_or_default()
    }

    /// A segment with no id, no elements and no bytes, to be filled by
    /// [`Segment::reparse`].
    pub(crate) const fn empty() -> Self {
        Self {
            index: 0,
            raw: &[],
            id: &[],
            elements: Vec::new(),
            terminated: false,
        }
    }

    /// Overwrites this segment with the parse of `frame`, reusing the element
    /// vector and the composite vectors already in it. Every field is
    /// replaced, and elements past the new count are dropped.
    pub(crate) fn reparse(&mut self, index: usize, frame: Frame<'a>, delims: &Delimiters) {
        let mut pieces = Pieces::new(frame.body, delims.element, delims.release);
        self.index = index;
        self.raw = frame.raw;
        self.id = pieces.next().unwrap_or_default();
        self.terminated = frame.terminated;
        let mut count = 0;
        for piece in pieces {
            match self.elements.get_mut(count) {
                Some(slot) => slot.reparse(piece, delims.component, delims.release),
                None => self
                    .elements
                    .push(Element::parse(piece, delims.component, delims.release)),
            }
            count += 1;
        }
        self.elements.truncate(count);
    }

    /// `true` when the frame had no content: `~~`, or trailing trivia.
    pub fn is_empty(&self) -> bool {
        self.id.is_empty() && self.elements.is_empty()
    }

    /// Element by its 1-based X12 position: `element(1)` is `XX01`.
    pub fn element(&self, position: usize) -> Option<&Element<'a>> {
        self.elements.get(position.checked_sub(1)?)
    }

    /// The value of an element, or of one of its components, as written.
    /// Component 1 of a simple element is the element itself, and a
    /// composite addressed without a component gives its first component.
    /// `None` when the segment does not have it.
    #[inline]
    pub(crate) fn leaf(&self, element: usize, component: Option<usize>) -> Option<&[u8]> {
        match (self.element(element)?, component) {
            (Element::Simple(value), None | Some(1)) => Some(value),
            (Element::Simple(_), Some(_)) => None,
            (Element::Composite(parts), component) => component
                .unwrap_or(1)
                .checked_sub(1)
                .and_then(|at| parts.get(at))
                .map(AsRef::as_ref),
        }
    }

    /// The bytes of one component of an element, as written. `element` and
    /// `component` are 1-based; component 1 of a simple element is the
    /// element itself. `None` when the segment does not have that place.
    pub fn component(&self, element: usize, component: usize) -> Option<&[u8]> {
        self.leaf(element, Some(component))
    }

    /// The whole text of an element: a composite's components are written
    /// back into `joined` with `separator` between them. `None` when the
    /// segment does not have the element.
    pub(crate) fn text<'s>(
        &'s self,
        element: usize,
        separator: u8,
        joined: &'s mut Vec<u8>,
    ) -> Option<&'s [u8]> {
        match self.element(element)? {
            Element::Simple(value) => Some(value),
            Element::Composite(parts) => {
                joined.clear();
                for (at, part) in parts.iter().enumerate() {
                    if at > 0 {
                        joined.push(separator);
                    }
                    joined.extend_from_slice(part);
                }
                Some(joined)
            }
        }
    }

    /// `true` when every `(position, value)` holds: the element at the
    /// position is simple and equal to the value. Trigger and column
    /// conditions read this way on purpose: a composite never satisfies a
    /// condition, whereas [`leaf`](Self::leaf), which qualifiers read, takes
    /// a composite's first component.
    #[inline]
    pub(crate) fn holds(&self, conditions: &[(usize, Vec<u8>)]) -> bool {
        conditions.iter().all(|(position, value)| {
            self.element(*position).and_then(Element::simple) == Some(value.as_slice())
        })
    }
}

#[cfg(test)]
mod tests;
