//! Writing a spec's tables back into a file.
//!
//! The folder holds: `plan.rs` (the write plan: where each loop's instances
//! and each element's value come from), `build.rs` (its construction from the
//! columns' compiled places), `place.rs` (the loops written
//! around the written ones and the position order of segments), `codes.rs`
//! (the occurrence a column's compiled place lands in, the conditions left
//! once its qualifier is taken out, and the refusal of a fixed qualifier
//! code its code list does not allow), `segments.rs` (the segments the
//! columns write, by repeat), `required.rs` (what a written loop requires and
//! the codes that fill it), `syntax.rs` (the syntax rules a written segment
//! cannot keep), `parents.rs` (the refusal of a loop written under several
//! parents), `refusal.rs` (why a spec cannot be written);
//! `writer.rs` (the entry points [`write()`] and [`write_with_findings`]),
//! `envelope.rs` (the caller's [`Envelope`] and the envelope segments'
//! values), `checked.rs` (the group codes and the checked date and time),
//! `written.rs` (which of the spec's tables a write reads, by the names
//! given), `data.rs` (the caller's tables bound to the spec's), `edges.rs` (a given
//! `edges` table read and checked against the spec), `lineage.rs` (its edges
//! as each instance's parent, kept for the rows the tables hold),
//! `settle.rs` (the rows' reference columns checked against the edges, and
//! the empty ones filled from them), `nest.rs`
//! (the rows nested by their references), `layout.rs` (what the walk works
//! out once per spec), `emit.rs` (the walk that writes the file),
//! `walk.rs` (the instances a loop takes inside an instance), `cells.rs`
//! (the parts of the segment being written), `hierarchy.rs` (the null numbers
//! of a hierarchical level, filled from the walk),
//! `render.rs` (values as text and segments as bytes), `trace.rs` (where
//! each written element came from), `finding.rs` (the findings and the write
//! error, without their text) and `tests/`. The text of the refusals,
//! findings and errors is in `problem/write/`.

mod build;
mod cells;
mod checked;
mod codes;
mod data;
mod edges;
mod emit;
mod envelope;
mod finding;
mod hierarchy;
mod layout;
mod lineage;
mod nest;
mod parents;
mod place;
mod plan;
mod refusal;
mod render;
mod required;
mod segments;
mod settle;
mod syntax;
#[cfg(test)]
mod tests;
mod trace;
mod walk;
mod writer;
mod written;

pub use checked::{EnvelopeValueError, GroupCode};
pub use envelope::{Envelope, Field as EnvelopeSource};
pub use finding::{EdgeFault, Finding, ValueOrigin, WriteError};
pub use plan::{
    ElementPlan, Instances, LoopPlan, SegmentPlan, SegmentSource, ValueSource, WritePlan,
};
pub use refusal::{LoopWriter, PlanError, Refusal};
pub use writer::{write, write_with_findings};
