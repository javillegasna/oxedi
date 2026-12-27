//! The numbers of the hierarchical levels the walk writes: a null id, parent
//! pointer or child code of the segment that opens a level takes the value
//! the walk gives it. A given one, empty text included, stays as given, and
//! the read back checks it.
//!
//! A level's number is its rank among the levels of its scope, the nearest
//! open instance that is not a level, whatever ids were given before it: the
//! number the read back expects there.

use crate::spec::{Hierarchy, LoopId};

use super::emit::Emitter;
use super::walk::Context;

/// What an open instance means to the numbers of the levels.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Open {
    /// Not a level: the levels opened in it so far.
    Scope { levels: usize },
    /// A level: its id as written, which the levels under it point at.
    Level { id: Vec<u8> },
}

/// The open instances, outermost first.
#[derive(Debug, Default)]
pub(super) struct OpenLevels(Vec<Open>);

impl OpenLevels {
    /// Counts the innermost instance, a level, in its scope and returns its
    /// rank, from 1.
    fn count(&mut self) -> usize {
        let scope = self.0.iter_mut().rev().find_map(|open| match open {
            Open::Scope { levels } => Some(levels),
            Open::Level { .. } => None,
        });
        scope.map_or(1, |levels| {
            *levels = levels.saturating_add(1);
            *levels
        })
    }

    /// The id written on the level the innermost instance sits under; empty
    /// for a top level.
    fn parent_id(&self) -> Vec<u8> {
        match self.0.iter().rev().nth(1) {
            Some(Open::Level { id }) => id.clone(),
            _ => Vec::new(),
        }
    }

    /// Keeps the id written on the innermost instance.
    fn name(&mut self, written: Vec<u8>) {
        if let Some(Open::Level { id }) = self.0.last_mut() {
            *id = written;
        }
    }
}

impl Emitter<'_> {
    /// The hierarchy the trigger of loop `id` declares; `None` when the loop
    /// is not a level.
    fn level(&self, id: LoopId) -> Option<Hierarchy> {
        self.spec.hierarchy(&self.spec.get(id).trigger.segment)
    }

    /// Opens an instance of loop `id` for the levels inside it.
    pub(super) fn open_level(&mut self, id: LoopId) {
        self.levels.0.push(match self.level(id) {
            Some(_) => Open::Level { id: Vec::new() },
            None => Open::Scope { levels: 0 },
        });
    }

    /// Closes the innermost open instance.
    pub(super) fn close_level(&mut self) {
        self.levels.0.pop();
    }

    /// Fills the null numbers of the segment being built, which opens an
    /// instance of loop `id` with `context`, when the loop is a level.
    pub(super) fn number_level(&mut self, id: LoopId, context: &Context) {
        let Some(hierarchy) = self.level(id) else {
            return;
        };
        let rank = self.levels.count();
        self.fill_null(hierarchy.id, rank.to_string().as_bytes());
        self.fill_null(hierarchy.parent, &self.levels.parent_id());
        if let Some(child_code) = hierarchy.child_code {
            let holds = self.holds_level(id, context);
            self.fill_null(child_code, if holds { b"1" } else { b"0" });
        }
        self.levels.name(self.built_text(hierarchy.id));
    }

    /// Whether the instance of loop `id` with `context` has a level right
    /// under it.
    fn holds_level(&self, id: LoopId, context: &Context) -> bool {
        (self.spec.get(id).children.iter())
            .any(|&child| self.level(child).is_some() && self.has_instance(child, context))
    }

    /// Gives `text` to simple element `element` of the segment being built
    /// when its cell is null.
    fn fill_null(&mut self, element: usize, text: &[u8]) {
        let null =
            (self.parts.iter_mut()).find(|part| part.element == element && part.text.is_none());
        if let Some(part) = null {
            let start = self.texts.len();
            self.texts.extend_from_slice(text);
            part.text = Some(start..self.texts.len());
        }
    }

    /// The text of simple element `element` of the segment being built;
    /// empty when nothing writes it.
    fn built_text(&self, element: usize) -> Vec<u8> {
        (self.parts.iter())
            .find(|part| part.element == element)
            .and_then(|part| self.texts.get(part.text.clone()?))
            .unwrap_or_default()
            .to_vec()
    }
}
