//! The version a spec declares it covers, and the choice of a spec by it.

use super::Spec;
use crate::element::Element;
use crate::segment::Segment;

/// The element of the first segment with a given id whose value says which
/// version of the format a document follows, and the values a spec covers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclaredVersion {
    /// Id of the segment that carries the version.
    pub segment: Vec<u8>,
    /// 1-based position of the element that holds it.
    pub element: usize,
    /// The values this spec covers, in the order written.
    pub values: Vec<Vec<u8>>,
}

impl DeclaredVersion {
    /// Whether `segment` settles this declaration: `None` when it is not the
    /// segment the declaration reads, otherwise whether its element holds one
    /// of the values. A composite element holds none of them.
    pub fn matches(&self, segment: &Segment<'_>) -> Option<bool> {
        if segment.id != self.segment.as_slice() {
            return None;
        }
        Some(match segment.element(self.element) {
            Some(Element::Simple(value)) => self.values.iter().any(|v| v == value.as_ref()),
            _ => false,
        })
    }
}

/// How far a candidate's declaration has been read.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Reading {
    Open,
    Matched,
    Missed,
}

impl Reading {
    /// Where a candidate starts: open when it declares a version.
    fn start(declared: Option<&DeclaredVersion>) -> Reading {
        match declared {
            Some(_) => Reading::Open,
            None => Reading::Missed,
        }
    }

    /// The reading after `segment`: an open candidate settles when the
    /// segment is the one its declaration names.
    fn after(self, declared: Option<&DeclaredVersion>, segment: &Segment<'_>) -> Reading {
        let found = declared.and_then(|version| version.matches(segment));
        match (self, found) {
            (Reading::Open, Some(true)) => Reading::Matched,
            (Reading::Open, Some(false)) => Reading::Missed,
            (reading, _) => reading,
        }
    }
}

/// The choice once every candidate before the first unmissed one has
/// missed: that one wins if it matched (`Some(Some(at))`), and none left
/// means no choice (`Some(None)`); `None` while it is still open.
fn settled(readings: &[Reading]) -> Option<Option<usize>> {
    match readings
        .iter()
        .enumerate()
        .find(|(_, reading)| **reading != Reading::Missed)
    {
        None => Some(None),
        Some((at, Reading::Matched)) => Some(Some(at)),
        Some(_) => None,
    }
}

/// The position of the first of the `candidates`' declared versions the
/// `segments` carry; `None` when they carry none. Segments are read only until the
/// choice is settled.
pub(crate) fn chosen<'s>(
    candidates: &[Option<&DeclaredVersion>],
    segments: impl IntoIterator<Item = Segment<'s>>,
) -> Option<usize> {
    let mut readings: Vec<Reading> = candidates.iter().copied().map(Reading::start).collect();
    let mut segments = segments.into_iter();
    loop {
        if let Some(choice) = settled(&readings) {
            return choice;
        }
        let Some(segment) = segments.next() else {
            return readings.iter().position(|&r| r == Reading::Matched);
        };
        for (reading, declared) in readings.iter_mut().zip(candidates) {
            *reading = reading.after(*declared, &segment);
        }
    }
}

impl Spec {
    /// The first of `candidates` whose declared version the document's
    /// `segments` carry, or `default` when none does.
    ///
    /// Each candidate is settled by the first segment with its declared
    /// segment id; a candidate that declares no version never matches.
    /// Segments are read only until the choice is settled, so for a
    /// declaration in the group header only the first few are read.
    pub fn select<'a, 's>(
        candidates: &[&'a Spec],
        default: &'a Spec,
        segments: impl IntoIterator<Item = Segment<'s>>,
    ) -> &'a Spec {
        let declared: Vec<_> = candidates.iter().map(|spec| spec.version()).collect();
        chosen(&declared, segments)
            .and_then(|at| candidates.get(at).copied())
            .unwrap_or(default)
    }

    /// The version this spec declares it covers, if it declares one.
    pub fn version(&self) -> Option<&DeclaredVersion> {
        self.version.as_ref()
    }
}
