//! The errors for what the spec does not define, and for batches that cannot start.

use super::AutomaticTablesError;
use crate::delimiters::IsaError;

/// A table name that the spec does not define.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownTable {
    /// The name as the caller wrote it.
    pub name: String,
    /// The names of the tables the spec defines, in spec order.
    pub tables: Vec<String>,
}

impl std::error::Error for UnknownTable {}

/// Tables named for a read that cannot be filled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NamedTablesError {
    /// A name no table of the spec has.
    Unknown(UnknownTable),
    /// A name the spec does not declare, looked up among the automatic
    /// tables, which cannot be derived.
    Automatic(AutomaticTablesError),
}

impl std::error::Error for NamedTablesError {}

impl From<AutomaticTablesError> for NamedTablesError {
    fn from(error: AutomaticTablesError) -> Self {
        NamedTablesError::Automatic(error)
    }
}

/// The loop a batch is cut at cannot be found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BatchLoopError {
    /// The spec has no loop of that name.
    Unknown {
        /// The name as the caller wrote it.
        by: String,
        /// The names of the loops the spec defines, in spec order.
        loops: Vec<String>,
    },
    /// The spec has no envelope loop to cut at.
    NoEnvelope,
}

impl std::error::Error for BatchLoopError {}

/// A stream of batches that cannot start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BatchesError {
    /// The delimiters cannot be found: the input does not start with a
    /// readable ISA segment.
    Delimiters(IsaError),
    /// The loop the batches are cut at cannot be found.
    Loop(BatchLoopError),
    /// The batches ask for every table, and the spec cannot derive its
    /// automatic tables.
    Automatic(AutomaticTablesError),
}

impl std::error::Error for BatchesError {}

/// A column that a table of the spec does not have.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownColumn {
    /// The table.
    pub table: String,
    /// The column as the caller wrote it.
    pub column: String,
    /// The table's columns, in schema order.
    pub columns: Vec<String>,
}

impl std::error::Error for UnknownColumn {}
