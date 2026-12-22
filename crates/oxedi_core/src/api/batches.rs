//! The batches of a stream, cut where an instance of a loop closes.

use std::ops::Deref;
use std::sync::Arc;

use super::choice::ChosenSpec;
use super::read::ReadOptions;
use super::transaction::check_segments;
use crate::column::Tables;
use crate::diagnostic::Diagnostic;
use crate::engine::Event;
use crate::process::Processor;
use crate::spec::{BatchLoopError, BatchesError, LoopId, OtherTransaction, Spec, TableSet};
use crate::spec_load::derivation;
use crate::tokenizer::Tokenizer;

/// The loop whose closing ends a batch.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum BatchBy {
    /// The envelope loop (a loop with a control) nested deepest; the first in
    /// spec order on a tie.
    #[default]
    InnermostEnvelope,
    /// The loop of this name.
    Loop(String),
}

impl BatchBy {
    /// The loop of `spec` this names: the first copy of a loop under several
    /// parents, every copy of which ends a batch.
    pub fn resolve(&self, spec: &Spec) -> Result<LoopId, BatchLoopError> {
        match self {
            BatchBy::Loop(name) => spec.loop_id(name).ok_or_else(|| {
                let defs = spec.loops().iter();
                let mut loops: Vec<String> = defs.map(|l| l.name.clone()).collect();
                // The copies of a loop under several parents are contiguous.
                loops.dedup();
                BatchLoopError::Unknown {
                    by: name.clone(),
                    loops,
                }
            }),
            BatchBy::InnermostEnvelope => {
                innermost_envelope(spec).ok_or(BatchLoopError::NoEnvelope)
            }
        }
    }
}

/// The deepest loop with a control, the first in spec order on a tie.
pub(super) fn innermost_envelope(spec: &Spec) -> Option<LoopId> {
    let depth = |mut parent: Option<LoopId>| {
        let mut depth = 0;
        while let Some(up) = parent {
            depth += 1;
            parent = spec.loops().get(up.index()).and_then(|l| l.parent);
        }
        depth
    };
    let enveloped = spec
        .loops()
        .iter()
        .enumerate()
        .filter(|(_, l)| l.control.is_some());
    // Reversed, so the last maximum is the first in spec order.
    enveloped
        .rev()
        .max_by_key(|(_, l)| depth(l.parent))
        .map(|(index, _)| spec.first_copy(LoopId(index)))
}

/// The tables and diagnostics produced since the previous batch.
///
/// Its `edges` table holds the edges of the loop instances that opened since
/// the previous batch. An edge's parent opened in the same batch or an
/// earlier one, so the edges of a batch and of those before it name every
/// parent; the parent's own data row may come in a later batch, since a row
/// is appended when its instance closes.
#[derive(Debug, Clone, PartialEq)]
pub struct Batch {
    /// The rows appended since the previous batch.
    pub tables: Tables,
    /// The diagnostics emitted since the previous batch, in stream order.
    pub diagnostics: Vec<Diagnostic>,
}

impl Batch {
    /// `true` when it holds no row and no diagnostic.
    pub fn is_empty(&self) -> bool {
        self.tables.iter().all(|table| table.is_empty()) && self.diagnostics.is_empty()
    }
}

/// Reads a stream and yields a batch each time an instance of the chosen loop
/// closes, and one more at the end when it holds a row or a diagnostic.
/// Joined in order, the batches hold the rows, edges and diagnostics of one
/// run over the whole stream; [`Batch`] says which edges each one carries.
/// `G` is the type that holds a given spec.
#[derive(Debug)]
pub struct Batches<'a, G = Arc<Spec>> {
    spec: ChosenSpec<&'a G>,
    segments: Tokenizer<'a>,
    processor: Processor<'a>,
    chosen: &'a Spec,
    /// The first copy of the loop whose closing ends a batch.
    by: LoopId,
    done: bool,
}

impl<'a, G: Deref<Target = Spec>> Batches<'a, G> {
    /// Batches of `bytes`, read as `options` say (the spec, the delimiters
    /// and the mask), filling the tables of `set` and cut as `by` says. The
    /// delimiters are found first, then the spec is chosen (a declared one
    /// from the file's header), then `by` is resolved in it, then the tables
    /// of the set are made: why the automatic tables cannot be derived is
    /// [`BatchesError::Automatic`].
    pub fn new(
        bytes: &'a [u8],
        options: ReadOptions<'a, &'a G>,
        by: &BatchBy,
        set: TableSet,
    ) -> Result<Self, BatchesError> {
        let header = (options.delimiters.tokenizer(bytes)).map_err(BatchesError::Delimiters)?;
        let delimiters = *header.delimiters();
        // Choosing a declared spec reads the header segments, so the batches
        // walk a fresh tokenizer from the first byte.
        let spec = options.spec.choose(header);
        let chosen = spec_of(&spec);
        let by = by.resolve(chosen).map_err(BatchesError::Loop)?;
        let processor = Processor::with_set(chosen, &delimiters, set, derivation())
            .map_err(BatchesError::Automatic)?;
        Ok(Self {
            spec,
            segments: Tokenizer::with_delimiters(bytes, delimiters),
            processor: processor.with_mask(options.mask),
            chosen,
            by,
            done: false,
        })
    }

    /// The columns the mask shows on purpose, the same for every batch; see
    /// [`Processor::shown`].
    pub fn shown(&self) -> &[String] {
        self.processor.shown()
    }

    /// The spec the batches are read with.
    pub fn spec(&self) -> &ChosenSpec<&'a G> {
        &self.spec
    }

    /// Refuses the stream as another transaction set or guide than its spec
    /// reads, by the rule of [`check_transaction`](super::check_transaction)
    /// and with its value. It reads the segments no batch has read yet, so
    /// before the first batch it answers for the whole stream, and it takes
    /// none of them from the batches: a stream that declares a version the
    /// spec covers costs the segments up to that declaration.
    pub fn check_transaction(&self) -> Result<(), OtherTransaction> {
        check_segments(self.chosen, &self.segments)
    }
}

/// The spec a choice settled on, for as long as the given one lives.
fn spec_of<'a, G: Deref<Target = Spec>>(chosen: &ChosenSpec<&'a G>) -> &'a Spec {
    match *chosen {
        ChosenSpec::Builtin(builtin) => &builtin.spec,
        ChosenSpec::Given(given) => given,
    }
}

impl<G> Iterator for Batches<'_, G> {
    type Item = Batch;

    fn next(&mut self) -> Option<Batch> {
        if self.done {
            return None;
        }
        let mut diagnostics = Vec::new();
        for segment in self.segments.by_ref() {
            let output = self.processor.feed(&segment);
            diagnostics.extend_from_slice(output.diagnostics());
            let ends = |event: &Event| match event {
                Event::LoopClosed { instance } => {
                    self.chosen.first_copy(instance.loop_id) == self.by
                }
                _ => false,
            };
            if output.events().iter().any(ends) {
                let tables = self.processor.take_tables();
                return Some(Batch {
                    tables,
                    diagnostics,
                });
            }
        }
        self.done = true;
        diagnostics.extend_from_slice(self.processor.finish().diagnostics());
        let tables = self.processor.take_tables();
        Some(Batch {
            tables,
            diagnostics,
        })
        .filter(|batch| !batch.is_empty())
    }
}
