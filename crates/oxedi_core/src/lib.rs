//! Lossless, fast, data-driven EDI 835 parser core.
//!
//! [`api`] is the door a binding uses; the stage modules below are for tests, benches and Rust
//! tools. Bytes in, structure out, in layers that each point back at the input:
//!
//! - [`tokenizer::Tokenizer`] reads the delimiters from the ISA and yields generic
//!   [`segment::Segment`]s lazily; [`segment::Segment::write_to`] writes them back.
//! - [`document::Document`] indexes every segment of a buffer once so any segment can be
//!   reached by index or byte span.
//! - [`spec::Spec`] is a JSON loop structure (parents, triggers, held segments, end
//!   segments, envelope controls), the names and types of each segment's
//!   elements, and the tables to project, and can be patched with JSON Merge
//!   Patch; it is composed from layer packages ([`spec_load::Package`],
//!   [`spec_load::Stack`]): an envelope, a dictionary, a transaction set, a
//!   guide and views; [`spec::Spec::builtin_835`] ships the 835 as such data, and
//!   [`spec::Spec::builtin_835_4010`] its 4010 version. A spec may declare the
//!   version it covers, and [`spec::Spec::select`] picks among specs by it.
//! - [`engine::LoopEngine`] interprets a segment stream against a spec and emits
//!   [`engine::Event`]s (loops opened and closed, segments captured or unmatched);
//!   [`tree::LoopTree`] collects those events into a tree of loop instances.
//! - [`check::StructureChecker`] reads the same events and reports structural
//!   [`diagnostic::Diagnostic`]s: unknown segments, implicit or unterminated loops, and
//!   envelope counts or control numbers that do not match.
//! - [`project::Projector`] reads the same events too: it checks every element the
//!   spec defines (required, type, length, code list, components) and fills the spec's
//!   tables, typed [`column::Table`]s of [`column::ColumnData`] laid out as Apache Arrow
//!   lays out its arrays, with each row pointing at the rows that enclose it.
//!   [`spec::spec_schema`] gives those tables' columns, types and references from
//!   the spec alone, without a file. [`summary::summarize`] computes the summaries
//!   the spec declares (counts, sums, the fields of one row) over them.
//! - [`write::write()`] turns tables with a spec's schema back into an
//!   interchange: each column written where the reader reads it, from the places
//!   compiled with the spec, the loop tree rebuilt from the tables'
//!   references, the envelope's counts and control numbers computed, and the
//!   written file read back so every finding names the cell it comes from.
//! - [`process::Processor`] feeds one segment at a time to the engine, the checker and
//!   the projector; [`process::Processor::run`] does it over a whole [`document::Document`].
//! - [`validate::validate`] answers whether a stack of package texts loads and
//!   what it can do (read, write, mask), and [`conformance::run_kit`] runs a
//!   conformance kit over bytes; tools use them, the built-ins' run-time path
//!   does not.
//! - [`problem`] writes the text of every problem the layers raise, which they
//!   raise as data, and gives each the one shape [`problem::Problem`] (a kind, a
//!   [`problem::Place`] and a detail), read whole as a [`problem::ProblemRecord`].
//!
//! The structure is data: no code in this crate is specific to the 835 beyond
//! the built-in spec it loads.

pub mod api;
pub mod check;
pub mod column;
pub mod conformance;
pub mod delimiters;
pub mod diagnostic;
pub mod document;
pub mod element;
pub mod engine;
pub mod frame;
pub mod mask;
pub mod message;
pub mod problem;
pub mod process;
pub mod project;
pub mod segment;
pub mod spec;
pub mod spec_load;
pub mod summary;
pub mod tokenizer;
pub mod tree;
pub mod trivia;
pub mod validate;
pub mod value;
pub mod vocabulary;
pub mod write;
