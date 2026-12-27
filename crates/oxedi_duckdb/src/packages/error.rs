//! The errors of loading a stack of package files. Each message names the
//! option or file that failed and what to change; the core's own text is
//! printed unchanged.

use std::fmt;

use oxedi_core::api::{AutomaticTablesError, Invalid};

/// Why a value is not a non-empty list of VARCHAR.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListFault {
    /// The list holds nothing.
    Empty,
    /// An item is NULL.
    Null {
        /// 1-based position of the item.
        position: usize,
    },
    /// The value or an item is not a VARCHAR.
    Type {
        /// The SQL type of the value.
        found: String,
    },
}

/// Why the packages a call gave do not make a stack.
#[derive(Debug)]
pub enum PackagesError {
    /// The list holds no file.
    Empty,
    /// A path of the list is NULL.
    NullPath {
        /// 1-based position in the list.
        position: usize,
    },
    /// `packages` is not a list of VARCHAR.
    PathType {
        /// The SQL type that was given.
        found: String,
    },
    /// `packages` and `version` were both given.
    WithVersion {
        /// The version given.
        version: String,
    },
    /// `packages` and `transaction` were both given.
    WithTransaction {
        /// The transaction set given.
        transaction: String,
    },
    /// `packages` and `guide` were both given.
    WithGuide {
        /// The guide given.
        guide: String,
    },
    /// DuckDB's file system could not open or read a file.
    File {
        /// The path as given.
        file: String,
        /// `open` or `read`.
        step: &'static str,
        /// DuckDB's message.
        message: String,
    },
    /// A file is not UTF-8 text.
    NotText {
        /// The path as given.
        file: String,
        /// 0-based offset of the first invalid byte.
        valid_up_to: usize,
    },
    /// The files do not load as a stack.
    Invalid {
        /// The paths, bases first and the top last.
        files: Vec<String>,
        /// The core's account of why.
        source: Box<Invalid>,
    },
    /// The stack declares no table and its own cannot be derived.
    Tables {
        /// The id of the top package.
        top: String,
        /// The core's account of why.
        source: AutomaticTablesError,
    },
}

impl From<ListFault> for PackagesError {
    fn from(fault: ListFault) -> PackagesError {
        match fault {
            ListFault::Empty => PackagesError::Empty,
            ListFault::Null { position } => PackagesError::NullPath { position },
            ListFault::Type { found } => PackagesError::PathType { found },
        }
    }
}

impl fmt::Display for PackagesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PackagesError::Empty => write!(
                f,
                "packages must not be empty; give the package files, bases first and the top last"
            ),
            PackagesError::NullPath { position } => write!(
                f,
                "every path of packages must be a string; path {position} is NULL"
            ),
            PackagesError::PathType { found } => {
                write!(f, "packages must be a list of VARCHAR; found {found}")
            }
            PackagesError::WithVersion { version } => write!(
                f,
                "packages and version both name the spec (version {version:?}); give packages \
                 for a stack of your own or version for a built-in, not both"
            ),
            PackagesError::WithTransaction { transaction } => write!(
                f,
                "packages and transaction both name the spec (transaction {transaction:?}); \
                 give packages for a stack of your own or transaction for a built-in, not both"
            ),
            PackagesError::WithGuide { guide } => write!(
                f,
                "packages and guide both name the spec (guide {guide:?}); give packages for a \
                 stack of your own or guide for a built-in, not both"
            ),
            PackagesError::File {
                file,
                step,
                message,
            } => write!(f, "packages: could not {step} {file:?}: {message}"),
            PackagesError::NotText { file, valid_up_to } => write!(
                f,
                "packages: {file:?} is not UTF-8 text (the first invalid byte is at offset \
                 {valid_up_to}); a package is JSON text"
            ),
            PackagesError::Invalid { files, source } => {
                let files = files
                    .iter()
                    .map(|file| format!("{file:?}"))
                    .collect::<Vec<_>>()
                    .join(", ");
                write!(
                    f,
                    "packages [{files}] do not load as a stack (the last file is the top, the \
                     others its bases): {source}"
                )
            }
            PackagesError::Tables { top, source } => write!(
                f,
                "packages: the stack topped by {top:?} declares no table, and the tables of \
                 its loops cannot be derived: {source}"
            ),
        }
    }
}

impl std::error::Error for PackagesError {}
