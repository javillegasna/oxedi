//! The text of the writer's problems.
//!
//! The folder holds: `refusal.rs` (why a spec cannot be written, and what to
//! change about it), `envelope.rs` (a date or a time the envelope cannot hold),
//! `finding.rs` (where a value came from, the findings about
//! written tables and the write error), `edge.rs` (what is wrong with a row
//! of a given `edges` table), `syntax.rs` (a syntax rule a written
//! segment cannot keep), `wording.rs` (the pieces those messages
//! are written from) and `tests.rs` (the pieces' text).

mod edge;
mod envelope;
mod finding;
mod refusal;
mod syntax;
mod wording;

#[cfg(test)]
mod tests;
