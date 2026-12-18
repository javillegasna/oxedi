//! Loading a spec: the typed model, its compilation into the schema of
//! [`crate::spec`], patches, the built-in specs and why a spec is rejected.
//! The schema never uses this module.
//!
//! Loading reads a spec's JSON whole into its typed model, then compiles the
//! model into a [`Spec`](crate::spec::Spec). The loader keeps the model
//! ([`LoadedSpec`]), patches it and compiles it again. Patches follow RFC
//! 7386: objects merge key by key, while arrays and scalars replace wholesale;
//! see [`LoadedSpec::merge_patch`] for what that means for a loop's
//! occurrences.
//!
//! Loading is split by responsibility: `model` the spec as typed data and
//! `strict` the deserializer that reads it; `build` the construction of a
//! [`Spec`](crate::spec::Spec) as a pipeline of steps, from JSON with
//! [`Spec::from_json`](crate::spec::Spec::from_json), and why a version
//! declaration is rejected; `build_copies` the compiled loops a spec's loops
//! become, one copy under each copy of each parent; `build_loops` the compilation of one loop and why
//! its control is rejected, `build_occurrences` that of its occurrences,
//! `build_entries` that of their code lists, `segments` that of the segments,
//! `syntax` that of a segment's syntax rules, `hierarchy` that of a
//! segment's hierarchy, `blocks` that of the blocks and why one is rejected,
//! `balance` that of the balancing rules,
//! `default_table` that of the default table, `compile` that of the tables,
//! `derive` the automatic tables a spec derives the first time they are asked for,
//! `every` the methods that ask for every table with that derivation,
//! `columns` that of one table column and `column_occurrence` the reading of the occurrence
//! a column names; `places` the type, target and the loops and occurrences each
//! column reads; `phi` the check of the columns flagged as patient data and of
//! the seed column; `exposure` what the party block says of a column that reads
//! a party, and the refusal of `clear` where it masks; `error` the load error and its `source`;
//! `occurrence_error`, `table_error` and `balance_error`
//! why an occurrence, a table or a balancing rule
//! is rejected (the text of each is in `problem/load/`); `loaded` the spec as a loader keeps it, its model beside its
//! compiled form; `patch` the merge patch; `builtin` the registry of shipped
//! specs by transaction and version, and the built-in 835 shortcuts;
//! `vocabulary` the spec's closed words and the elements key, one table each;
//! `kit` the conformance kit's manifest, read strictly; `package` the layers
//! of a package, its identity, the stack of packages a spec is composed from
//! and the check that a package only narrows its bases.

mod balance;
mod balance_error;
mod blocks;
mod build;
mod build_copies;
mod build_entries;
mod build_loops;
mod build_occurrences;
mod builtin;
mod column_occurrence;
mod columns;
mod compile;
mod default_table;
mod derive;
mod error;
mod every;
mod exposure;
mod hierarchy;
mod kit;
mod loaded;
mod model;
mod occurrence_error;
mod package;
mod patch;
mod phi;
mod places;
mod segments;
mod strict;
mod syntax;
mod table_error;
#[cfg(test)]
mod tests;
mod vocabulary;

pub use balance_error::BalanceError;
pub use blocks::BlockError;
pub use build::VersionError;
pub use build_loops::ControlError;
pub use builtin::{Builtin, UnknownVersion, Version};
pub use error::{ListProblem, SpecError, UnderProblem};
pub use every::derivation;
pub use hierarchy::{HierarchyError, HierarchyRole};
pub use kit::{Kit, KitCase, KitError, KitHeader, KitOutput, KitPath};
pub use loaded::LoadedSpec;
pub use model::{
    BalanceModel, BlockIdsModel, BlockModel, CodeNameModel, ColumnModel, ControlModel,
    ElementEntryModel, ElementModel, HierarchyModel, LoopModel, OccurrenceModel, QualifierModel,
    RepeatModel, SegmentModel, SpecModel, TableModel, TermModel, TextOrList, TriggerModel,
    UnderModel, VersionModel,
};
pub use occurrence_error::OccurrenceError;
pub use package::{
    Change, ChangeKind, Composed, Guide, HeaderError, IdError, IdPart, Layer, Layers, Package,
    PackageHeader, PackageId, Release, Role, Scope, Stack, StackError, Step, TransactionSet,
};
pub use patch::merge_patch;
pub use segments::ElementDefError;
pub use syntax::{SyntaxRuleError, read_syntax_rule};
pub use table_error::{
    AnchorPositions, BlockMask, LoopNameClash, LoopSegments, PartyRoles, TableDefError,
};
pub use vocabulary::ElementPosition;
