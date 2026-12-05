//! The loop engine: a state machine fed one segment at a time, driven by a spec.
//!
//! The engine keeps a stack of open loops. For each segment it tries, in
//! order: a trigger of a child of any open loop (innermost first) or of the
//! root; a segment some open loop holds (innermost first; the loop's end
//! segment also closes it); a trigger whose ancestors are not open, which
//! opens them implicitly; and otherwise the segment is unmatched. Events refer
//! to segments by index and are returned as a slice of a reused buffer.
//!
//! `instance.rs` holds [`Instance`] and [`InstanceId`], one numbered
//! occurrence of a loop; `lineage.rs` the path of an instance from a step's
//! events; `paths.rs` the paths of chosen segments of a stream; `mod.rs`
//! holds the engine and its events.

mod instance;
mod lineage;
mod paths;

pub use instance::{Instance, InstanceId};
pub use lineage::{lineage, named_lineage};
pub use paths::loop_paths;

use std::cmp::Reverse;

use crate::segment::Segment;
use crate::spec::{LoopId, OccurrenceId, Spec};

/// What the engine observed while consuming one segment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// A loop started; `implicit` when it was opened to host a descendant
    /// whose ancestors were absent from the input.
    LoopOpened {
        /// The occurrence that opened.
        instance: Instance,
        /// `true` when no segment of its own opened it.
        implicit: bool,
        /// Index of the trigger segment that caused the opening: the loop's
        /// own trigger, or for an implicit opening the trigger of the
        /// descendant that needed it.
        segment: usize,
    },
    /// A loop ended.
    LoopClosed {
        /// The occurrence that closed.
        instance: Instance,
    },
    /// A segment belongs to the given occurrence of a loop.
    Captured {
        /// The occurrence holding the segment.
        instance: Instance,
        /// Index of the segment in the stream.
        segment: usize,
        /// The occurrence of the loop the segment matched; `None` when no
        /// occurrence of the loop matches the segment.
        occurrence: Option<OccurrenceId>,
    },
    /// No loop could hold the segment; the path is unchanged. The segment
    /// itself is found by index through [`Document::segment`] or
    /// [`Document::spans`]; `within` is the innermost open occurrence at
    /// that moment (in a [`LoopTree`], the node whose `unmatched` list holds
    /// the index).
    ///
    /// [`Document::segment`]: crate::document::Document::segment
    /// [`Document::spans`]: crate::document::Document::spans
    /// [`LoopTree`]: crate::tree::LoopTree
    Unmatched {
        /// Index of the segment in the stream.
        segment: usize,
        /// The innermost open occurrence; `None` at the top level.
        within: Option<Instance>,
    },
    /// The segment has no content (`~~` or trailing trivia).
    Empty {
        /// Index of the segment in the stream.
        segment: usize,
    },
}

impl Event {
    /// The instance the event is about: the one opened, closed or capturing,
    /// or the one an unmatched segment fell in. `None` for an empty segment
    /// and for an unmatched one at the top level.
    pub fn instance(&self) -> Option<Instance> {
        match *self {
            Self::LoopOpened { instance, .. }
            | Self::LoopClosed { instance }
            | Self::Captured { instance, .. } => Some(instance),
            Self::Unmatched { within, .. } => within,
            Self::Empty { .. } => None,
        }
    }

    /// Whether this event closes an occurrence of `loop_id`, that copy only for a copied loop.
    pub fn closes(&self, loop_id: LoopId) -> bool {
        matches!(self, Self::LoopClosed { instance } if instance.loop_id == loop_id)
    }
}

/// Interprets a segment stream against a spec.
#[derive(Debug, Clone)]
pub struct LoopEngine<'s> {
    spec: &'s Spec,
    stack: Vec<Instance>,
    /// Occurrences opened so far per loop name, indexed by the
    /// [`LoopId::index`] of the name's first copy.
    counters: Vec<usize>,
    /// Instances opened so far: the next [`InstanceId`].
    next_id: usize,
    events: Vec<Event>,
    /// Scratch for the ancestor chain of an implicit open.
    chain: Vec<LoopId>,
}

impl<'s> LoopEngine<'s> {
    /// An engine at the root, with nothing open.
    pub fn new(spec: &'s Spec) -> Self {
        Self {
            spec,
            stack: Vec::new(),
            counters: vec![0; spec.loops().len()],
            next_id: 0,
            events: Vec::new(),
            chain: Vec::new(),
        }
    }

    /// The spec in use.
    pub fn spec(&self) -> &'s Spec {
        self.spec
    }

    /// Open loops, outermost first.
    pub fn path(&self) -> &[Instance] {
        &self.stack
    }

    /// Consumes one segment and returns what happened. The slice is valid
    /// until the next call.
    pub fn feed(&mut self, segment: &Segment<'_>) -> &[Event] {
        self.events.clear();
        let index = segment.index;
        if segment.is_empty() {
            self.events.push(Event::Empty { segment: index });
            return &self.events;
        }

        if !(self.open_child(segment) || self.hold(segment) || self.open_with_ancestors(segment)) {
            let within = self.stack.last().copied();
            self.events.push(Event::Unmatched {
                segment: index,
                within,
            });
        }
        &self.events
    }

    /// Closes every open loop, innermost first. Call once the stream ends.
    /// The engine is then back at the root: feeding it again behaves like a
    /// fresh engine.
    pub fn finish(&mut self) -> &[Event] {
        self.events.clear();
        self.close_to(0);
        self.counters.fill(0);
        self.next_id = 0;
        &self.events
    }

    /// A trigger of a child of any open loop, innermost first, or of the root:
    /// closes down to that parent, opens the child and captures the segment.
    fn open_child(&mut self, segment: &Segment<'_>) -> bool {
        for depth in (0..=self.stack.len()).rev() {
            let parent = depth.checked_sub(1).map(|i| self.stack[i].loop_id);
            if let Some(child) = self.spec.matching_child(parent, segment) {
                self.close_to(depth);
                let instance = self.open(child, false, segment.index);
                self.capture(instance, segment);
                return true;
            }
        }
        false
    }

    /// A segment some open loop holds, innermost first; the loop's end
    /// segment also closes it.
    fn hold(&mut self, segment: &Segment<'_>) -> bool {
        for depth in (1..=self.stack.len()).rev() {
            let instance = self.stack[depth - 1];
            let def = self.spec.get(instance.loop_id);
            if def.accepts(segment.id) {
                let closes = def.end.as_deref() == Some(segment.id);
                self.close_to(depth);
                self.capture(instance, segment);
                if closes {
                    self.close_to(depth - 1);
                }
                return true;
            }
        }
        false
    }

    /// A trigger whose ancestors are not all open: keeps the nearest open
    /// ancestor, opens the missing ones implicitly, then the target. Of the
    /// copies of the matched loop, the target is the one
    /// [`copy_to_open`](Self::copy_to_open) picks.
    fn open_with_ancestors(&mut self, segment: &Segment<'_>) -> bool {
        let Some(matched) = self.spec.matching_any(segment) else {
            return false;
        };
        let index = segment.index;
        let mut chain = std::mem::take(&mut self.chain);
        let target = self.copy_to_open(matched, &mut chain);
        let (depth, first_missing) = self.nearest_open(&chain);
        self.close_to(depth);
        for &ancestor in &chain[first_missing..] {
            self.open(ancestor, true, index);
        }
        self.chain = chain;
        let instance = self.open(target, false, index);
        self.capture(instance, segment);
        true
    }

    /// The copy of `matched` whose nearest open ancestor is deepest, with its
    /// ancestor chain written into `chain`. A tie goes to the copy with the
    /// fewest ancestors left to open implicitly, so the order of a parent
    /// list does not decide which loops a file holds, then to the lower id.
    /// A loop with one copy is itself, with no comparison.
    fn copy_to_open(&self, matched: LoopId, chain: &mut Vec<LoopId>) -> LoopId {
        let spec = self.spec;
        let target = match spec.copies(matched).nth(1) {
            None => matched,
            Some(_) => (spec.copies(matched))
                .max_by_key(|&copy| {
                    spec.ancestors_into(copy, chain);
                    let (depth, first_missing) = self.nearest_open(chain);
                    (depth, Reverse(chain.len() - first_missing), Reverse(copy))
                })
                .unwrap_or(matched),
        };
        spec.ancestors_into(target, chain);
        target
    }

    /// Of an ancestor chain (root-most first), the stack depth that keeps
    /// its nearest open member and the chain index of the first member after
    /// it, which is missing; `(0, 0)` when none is open.
    fn nearest_open(&self, chain: &[LoopId]) -> (usize, usize) {
        (chain.iter().enumerate().rev())
            .find_map(|(i, ancestor)| {
                self.stack
                    .iter()
                    .position(|open| open.loop_id == *ancestor)
                    .map(|pos| (pos + 1, i + 1))
            })
            .unwrap_or((0, 0))
    }

    /// Pushes a new occurrence of `id` and reports it.
    fn open(&mut self, id: LoopId, implicit: bool, segment: usize) -> Instance {
        // The counters are sized from the spec that made every `LoopId`;
        // every copy of a name counts on its first copy, so ordinals run per
        // name.
        let count = &mut self.counters[self.spec.first_copy(id).index()];
        *count = count.saturating_add(1);
        let ordinal = *count;
        let instance = Instance {
            id: InstanceId::new(self.next_id),
            loop_id: id,
            ordinal_in_stream: ordinal,
            parent: self.stack.last().map(|top| top.id),
        };
        self.stack.push(instance);
        self.next_id = self.next_id.saturating_add(1);
        self.events.push(Event::LoopOpened {
            instance,
            implicit,
            segment,
        });
        instance
    }

    /// Reports `segment` as held by `instance`, with the occurrence the spec
    /// matches it to in that loop.
    fn capture(&mut self, instance: Instance, segment: &Segment<'_>) {
        self.events.push(Event::Captured {
            instance,
            segment: segment.index,
            occurrence: self.spec.occurrence_of(instance.loop_id, segment),
        });
    }

    fn close_to(&mut self, depth: usize) {
        while self.stack.len() > depth {
            if let Some(open) = self.stack.pop() {
                self.events.push(Event::LoopClosed { instance: open });
            }
        }
    }
}

#[cfg(test)]
mod tests;
